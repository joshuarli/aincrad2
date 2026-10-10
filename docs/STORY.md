# Story: recognising and telling what happened

The chronicle records what happened (worldlab.md §1). This document is about reading
it back as story: recognising shapes in it, choosing what is worth telling, and saying
it in words. Three parts, none of which the simulation reads:

- **Recognition.** Authored observer patterns (storylets) over typed chronicle events.
  The runtime is `a2-story` (`crates/story`), the patterns are the story pack
  (`content/rules/story/`), and `a2_analysis::stories` adapts a world's chronicle to it.
- **Notability.** One reckoning, in `a2_analysis::notability`, of how much each event is
  worth telling.
- **Telling.** The words: the telling pack (`content/rules/telling/`,
  `a2_content::telling`) and the tellers in `a2-analysis` that use it for lives, ties,
  outings, threads and deaths.

Offer storylets, which are part of a person's decisions, are in
[STORYLETS.md](STORYLETS.md). The commands that read a run (`stories`, `bio`, `history`,
`prose`, `notable`) are in [worldlab.md](worldlab.md).

## 1. Rules

1. **Patterns follow histories.** A pattern is written after its shape has been seen in
   saved runs, never before. The simulation is not tuned to make a pattern match:
   *simulate causes, not desired outcomes*. A pattern that matches in no world is a
   finding about the pattern, or about a missing cause, never a tuning target.
2. **Three causal words, never aliases.** `after` is chronology. `because` is a recorded
   causal ancestor. `directly-because` is a recorded direct reason. A pattern says which
   it means, and the compiler never weakens one into another.
3. **No present truth in place of past truth.** An event's payload is immutable and is
   all a pattern may read. A person's state "at" an event is read only through the
   events that changed it, and there is no read of the present at all (§3.5).
4. **Recognised from the last event.** A completed pattern is found by starting at the
   event that completes it and binding backwards. Following half-finished shapes
   forward is a different job with different costs, and is not built (§8). A stage that
   may come after the core is not a half-finished match: it is a keyed read of the events
   after the core, limited by a horizon, made when a card is told (§4.5), so the costs of
   §8 do not apply to it. The stages before the core are matched; the stages after it are read, as of the moment told.
5. **Recognition is not ranking.** A match says a shape occurred. Whether it is worth a
   line, to whom, and when, is the reader's decision. No pattern carries a pacing rule.
   A match is weighed by how common it is in its world: a line most lives could be told
   is a story about none of them, however heavy its authored weight (§6.3).
6. **Derived, deterministic, inert.** Matches are a pure function of the story pack and
   the chronicle. They can be deleted and rebuilt. `a2-sim` does not depend on
   `a2-story`, so nothing in the simulation can read them.
7. **Bounded by construction.** Every variable is bound from a field of an event, from a
   lookup keyed by something already bound, or from a relation whose size the schema
   bounds. A pattern with no such plan does not compile. No run ever stops a match
   because it took too long.
8. **A statistic is not a story.** A question about the population ("five who stayed in
   town were more timid than the mean") is an analysis metric (`town_stayers`).
9. **Tools before patterns.** `explain` and `why-not` ship with the runtime. A pattern
   nobody can debug is not kept.

## 2. Three kinds of recognition

| Kind | Reads | Its result is | Built |
|---|---|---|---|
| **offer** | one person's view | an act that person could have made anyway | yes, as world-pack storylets ([STORYLETS.md](STORYLETS.md)) |
| **observe** | the chronicle | a match in a log nothing in the world reads | yes, this document |
| **earn** | what one person has themselves lived | that person's own state, which their decisions and the rules read | no (§8) |

An offer runs with content and the deciding person's view and nothing else, and can
produce only an act that `apply` validates like any other. Whether an offer's logic
(its predicates, selectors and act builders) should be authored in the pattern
language is one decision, to be taken for methods and considerations together; until
then it stays named Rust functions.

Earned recognition is the third thing: lifestyle traits (ways of life) are earned by
counted acts and change what a person enjoys, and relationship roles earned on an edge
(partner, rival, mentor) would be read by fights and decisions. Both have the shape of
a keyed count over events, but because the simulation reads them they may not be
observe patterns: world code computes ways of life, and relationship roles are not
built. `a2-story` depends on no workspace crate but `a2-base` and knows neither the
world nor the analysis crate, so the simulation could host an `earn` runtime one day
without learning about story logs.

## 3. The model

### 3.1 Events have schemas

Every chronicle kind declares what its parts are (§4.1):

- **Roles** for its actors, in slot order: single roles, at most one optional role,
  and at most one group role last, with its largest size.
- **Fields** for what else it carries: the item, the commitment, a fact, and up to two
  numbers, each with a name and a type (a count, or an id in one of the domains of
  `a2_content::ChronicleDomain`).

Every event also has its id, its time and its place.

The simulation's writers record typed `Receipt` values (`sim::receipt`), generated with
the pack's expected schemas from one list in `a2_content::native_chronicles`. Rust
checks each receipt field's type against its declared domain; pack compilation and
loading refuse an authored schema that differs from the native contract; and
`World::record` checks every event against its schema in every build profile and fails
loudly: the wrong number of actors, an undeclared or missing slot, an id outside its
domain, causes on a kind that does not declare `caused`, or more than eight direct
causes. The one `ChronicleDomain` enum is shared by the schema compiler, the recorder,
the sentence checker and the story pack.

### 3.2 Cause is a recorded relation

An event has **direct causes**: the earlier events its reasons name and, for a reason
that names a commitment, the earlier events that carry that commitment. An edge to an
event that is not strictly earlier in chronicle order (time, then id) is not a cause.
Nothing else is: not a belief, not a consideration, not a memory slot, because what a
memory slot holds now is not what it held then.

`a2_analysis::history::Causes` indexes this relation once per chronicle and serves
`worldlab why`, biographies, notability and recognition. Scoring terms and causal
references are kept apart on an event: a schema marked `decided-by` records its actor's
current decision event as a cause, an intention change cites the goal it serves, and a
goal keeps its origin.

Where the resolver knows what an event follows, it records the edge and nothing reconstructs it. A `death`
cites the fight (`fight-fought`) it fell in and the decision that sent the fighter in, the trap that sprang,
or the bleeding or infection that killed them with the fight or trap that dealt the wound. `grief`,
`wake-kept` and `home-inherited` cite the death they follow. `heir-named` is `decided-by` its owner, cites
the plan they were acting on and records the home the owner held when they named the heir. `fidelity-breached` cites the wedding of the marriage it breaks, and a repeat
cites the wedding, not the earlier breach. `affair-discovered` cites what the teller had the affair from: their
own breach, or the sighting, telling or rumour they heard it in. `commitment-kept` and `commitment-broken` cite
their promise, which resolves to its proposal. `raid-left` cites the raid's muster. `goal-adopted` cites the
career change that put the person in the career that set the goal. `lasting-injury`, `bleeding-stopped` and
`bleeding-stopped-by` cite the fight or trap that dealt the wound, which each wound remembers (`Wounding.dealt_in`).

- `directly-because "x"`: stage x's event is a direct cause of this one.
- `because "x"`: there is a chain of direct causes from this event to x's, of at most
  eight links. The limit is part of the meaning and is why the walk is bounded.
- `after "x"`: this event is later than x's. Stages are listed in the order they
  happened, so every stage is already after those above it; the word exists to carry a
  minimum gap (`after "x" days=5`). `within "x" days=7` is the maximum.

### 3.3 A pattern is stages, matched from the last one

A pattern lists **stages** in the order they happened. A stage names one or more event
kinds, binds roles and fields to variables, and filters. A variable that appears in two
stages must have the same value in both: that is the join.

The last stage is the **trigger**. For each event of the trigger's kinds, in chronicle
order, the runtime binds the trigger and then every other stage, each through one of
two access paths chosen when the pack is compiled:

- **causes**, when a later stage says `because` or `directly-because` it: the
  candidates are the direct causes, or the ancestors, of that later event;
- **a keyed lookup**, when one of its roles or fields is bound to a variable that
  already has a value: the candidates are the events of its kinds with that value in
  that place, from an index.

A stage with neither is refused at compile time, naming the stage and the variables it
leaves unbound (rule 7). A stage with no kind matches any event and is reached only as a
cause, or by its own id. The key of a lookup may be a person, an item, a commitment, a
place, a fact's argument: anything but a number.

**Which earlier event binds.** An **instance** is a trigger event together with the
values that identify it: the cast, or under a tally the key and the counted variable.
Candidates are tried latest first, so each instance is built from the most recent
events that give it: two bindings that differ only in which events bound them read as
one story. One refusal by one person of another is one match however many broken
promises lie behind it; a buyer cheated by two sellers is two.

**A group role** binds one variable to any one member, or several variables to distinct
members in ascending id order. On the trigger each choice of members is its own
instance, so one hunt by four people is four trios. The compiler refuses a group binding
with more than 64 choices at the role's largest size.

**A negative stage** (`unless`) names two stages and matches when no event fits it
between theirs. Every variable it uses must be bound by a positive stage, and one of its
bindings is the key its candidates are looked up by.

**An optional stage** (`optional`) is found backwards like any other, by the same two
access paths, and a match without it is the same match. Nothing else may depend on what
it alone binds: a later stage cannot be looked up by it, a filter of another stage cannot
read it, a negative stage cannot lie between it, and a stage that is a cause of an optional
stage must be optional itself. The compiler refuses each, naming the stage.

**A folded stage** (`many`) takes every event that fits instead of the latest one, so
that a thief's earlier takings or a march's earlier retreats are one count and not a pile of
matches. A fold constrains nothing after it: it binds at most one variable nothing else
binds, the values that variable took are the fold's roster (§3.6), and no other stage may
cite it as a cause or read it. A folded last stage is how an episode grows (§3.6). A fold
may also be optional.

**A stage after the core** (`horizon days=N`, listed after the core) is read forward when a card is told (§4.5), never during recognition. It
is a keyed read of the events of its kinds that came after the core event, no later than its horizon after it, among those recorded by the
moment told, so a floor tab told at an earlier moment gets the card as it stood then. It is not a pool of half-finished matches, so the costs of
forward recognition (§8) do not apply. It is always optional. Variables the core bound are joined; variables only it binds belong to optional roles or to
a roster; a link may hold it to the core or to a stage after the core before it. A card with such stages ends in one of three ways at the moment told: by the
stage that came (`outcome "<stage>"`), still open if the horizon of what it awaits has not passed (`open`), or lapsed (`lapsed`); a card is never open
past the horizon.

**An unordered stage** (`unordered`) is an optional stage held to the others by time alone: the injury, the strain and the last blow of one fight come
in no order the stage list could state. It is bounded by the core and bounds nothing before it, and is found by its key.

**A symmetric pair** (`bind-pair "<field>" "<field>" "<x>" "<y>"`) binds two fields of one event that name the same two things whichever way round,
as a wedding names its spouses: the stage fits when the pair of values is the pair of variables in either order. It is found through either field. Where
neither variable is bound, the pair is taken lower id first, so one pair is one instance. **A group-valued variable** (`bind-group "<field>" "<x>"`) holds
the whole group, so two stages can agree on it, and `member(who, group)` asks whether a person is among it.

### 3.4 A tally counts instances

A pattern may end by counting the instances its stages produce:

- `per` names the key: the variables one count is kept for;
- the measure is the number of instances, or the number of `distinct` values of one
  variable;
- `at-least` is the threshold; `span-days` optionally requires the counted instances to
  lie within that many days of each other.

A tally **latches**. The match is the instance that first brings a key to the threshold,
and that key never matches again. Its evidence is the trigger events that carried it
there: the first to contribute each distinct value, or the first `at-least` instances.
Under a span it is each value's latest contribution that is counted and cited.

### 3.5 State is read through the events that changed it

A pattern cannot ask what someone's career, home or company was at the time of an event,
or is now. It can ask for the event that made it so and that nothing unmade it since:

```kdl
stage "trade" { kind "career-change"; bind "who" "p"; where "eq(career, career:smith)" }
stage "offer" { kind "group-joined"; bind "member" "p" }
unless "retrained" { kind "career-change"; bind "who" "p"; between "trade" "offer" }
```

There is no present truth to substitute and no historical read the chronicle does not
carry. State that no event records cannot be asked about, and the fix is an event.

A constraint holds at the stage it is written on: a filter on a stage is true when that
stage's event happened. `specialist-smith` is the worked example. It counts five
different customers tempered for, and does not test that the smith's career is Smith at
the end of the run, which would be a read of final state. A smith who retrained
afterwards is still recognised, and so is someone with a smith's custom who never took
the career; "five customers served while a Smith" would be the three lines above added
to it.

### 3.6 A match

A match (`a2_story::StoryMatch`) is a storylet, its **cast** (the values of the
variables the storylet lists, in that order), the event that completed it, and its
**evidence** (the stage events in order, or a tally's as above).

- **Identity** is storylet and cast. A cast taken from a group role is already in
  ascending order, so three people are one cast however they stood. A storylet that names
  its parts with `role` has as its cast the roles every match has, or the variables of its
  `identity` clause, and an episode is a match of one identity (below).
- **Order.** Matches are numbered by completing event (time, then id), then storylet,
  then cast. A rebuild gives the same numbers.
- **Repeats.** A storylet's `cooldown-minutes` marks a match as a repeat when a match of
  the same identity that was not itself a repeat completed less than that long before.
  Repeats are kept and marked. Counts, gates and tools read every match; a reader telling
  a story reads those that are not repeats.
- **Episodes.** A storylet with an `episode-gap` and a folded last stage does not repeat: matches of one
  identity, each within the gap of the one before, are one match that began at the first and
  folds the last stage's later events into it, so one thief or one marriage is one match
  however many witnesses and repeats. A match also keeps the event of each stage
  (`stage_events`, none for an optional stage that was absent) and the events of each folded
  stage with the value its roster variable took there (`folds`); a roster is the distinct
  values of a fold, ascending, the first few named and the rest counted. A non-roster role
  takes the value it had in the instance that began the episode. The match depends only on
  events up to its completing event, plus the later events its own last stage folds in, which
  carry their own times so that a card told at an earlier moment leaves them out.
- **No randomness.** Recognition draws none.

## 4. The notation

Each world chronicle kind declares its schema in the world pack
(`content/rules/world/chronicle*.kdl` and beside the rules that record it), so
`World::record` can check an event without loading the story runtime. Its sentence is
in the telling pack (§6.1). Observer patterns live in `content/rules/story/` and compile
into the separate **story pack** against the world's chronicle kinds and ids. A schema
change changes the world fingerprint because it changes the event contract; a pattern or
a sentence change leaves it alone, so a saved run can be recognised and told again with
edited patterns and words.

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

Every event also has the fields `event` (itself), `time` (minutes) and `place`. The
other children of a `chronicle` declaration (`significance`, `magnitude-curve`, `strain`,
`deed`, `karma`, `luck`) are its weight and its consequences in the world, not part of
its schema.

A fact's two arguments are typed by its fact kind, which an event schema cannot know.
They are read as `arg` values: a filter may compare one with a variable of any id type
or pass it to a content table. It is the one loose place in the types. Fact arguments of
`FactType::Trap` and `FactType::Room` map to the `trap` and `hidden-room` domains.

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

It reads: a promise was asked for; b broke it and a, a party to it, did not; a later
turned b away, citing that break, for the first time since it. Each clause is there for
a reason: a refusal may cite every remembered break whether or not it decided the
answer, so the break must be a direct reason of this refusal; nearly all broken
promises are lapses both sides share, which `mutual` excludes; and only the first
refusal since the break is the story (`earlier`). A world refusal cites a memory only
when removing it would have turned the answer.

| Part | Meaning |
|---|---|
| `stage "<name>" { … }` | a positive stage; stages are in the order they happened and the last is the trigger |
| `unless "<name>" { … between "<a>" "<b>" }` | a negative stage between two positive ones |
| in a stage: `kind` | one or more chronicle kinds; every role and field the stage uses must exist in each with one type |
| `bind "<role or field>" "<var>"…` | the variable takes that value, or must equal it if already bound. Several variables only on a group role. Binding a fact binds `<var>-kind`, `<var>-first` and `<var>-second` |
| `where "<expression>"` | a filter (§4.3); repeated lines all hold |
| `because`, `directly-because`, `after`, `within` | links to an earlier stage (§3.2); the last two take `days=` or `minutes=` |
| `per`, `distinct`, `at-least`, `span-days` | the tally (§3.4) |
| `cast "<var>"…` | the match's cast, in presentation order; several `cast` lines add up. `as="person"` on a line with one variable says what an `arg` variable is. Under a tally the cast is drawn from the key |
| `weight`, `cooldown-minutes` | the salience weight and repeat window |
| `told "<var>"… "<line>" [many="<line>"]` | the line a match puts in the life of whoever holds one of the named cast variables. Tokens: `{var}` for any variable the match holds, `{others}` for the rest of the cast's people (such a line is told once of each person, of everyone they shared the storylet with), `{first-day}`, `{last-day}`, and `{stage.day}` for a staged match. `many` is the counted form: several matches of the storylet in one life are one line, with `{count}`, `{first-day}`, `{last-day}` and `{others}` |
| `history "<chapter>" "<line>"` | the line it puts in the world's history: `company`, `work`, `consequences`, `reach` or `nerve`. Said of the storylet's match that rests on the most notable events, and placed in the history's threads (§6.4) |
| `required` | a full-length batch must show the storylet (worldlab.md §8) |
| `form`, `family`, `stakes` | what it is (`episode`, `habit` or `moment`; inferred as a tally is a habit, one stage a moment and anything else an episode); the family it belongs to for the limit on how many of one a surface tells (the storylet's own name if none); what it puts at risk, in the points of a telling sentence's `stakes=` |
| `role "<name>" "<var>" [optional=#true] [many=N]` | names a part of the shape and replaces `cast`. A role every match has is the cast, unless an `identity` line says otherwise. `optional` is for a variable only an optional stage binds. `many=N` is a roster: bound by one folded stage and nothing else, at most N of its values named |
| `identity "<var>"…`, `episode-gap days=N` | the variables that make two matches one, and how long a quiet stretch ends an episode; a folded last stage, the gap and (by default) the roles every match has go together |
| in a stage: `horizon days=N`, `unordered`, `bind-pair`, `bind-group` | a stage read forward after the core (§3.3); an optional stage in no order with its fellows; two fields that name a pair either way round; the whole of a group field in one variable |
| in a stage: `phase`, `optional`, `many` | the part the stage plays in the telling (`setup`, `act`, `complication`, `turn`, `resolution`, `aftermath`, `feeling`); that the stage may be absent; that it takes every event that fits (§3.3) |
| `title`, `lead`, `dek`, `beat`, `feel`, `why`, `why-gap`, `outcome` | the words of a card (§4.5) |

A cast may hold fewer variables than the stages bind, so only some of those a storylet
is about are told it. A line is told of any role that is not a roster. A storylet carries no `anchor` and no `require`: the trigger is
the last stage.

### 4.3 Expressions

A filter is a string in the function-call form the battle doctrines use, read by the
same parser: `ge(plus, 1)`, `and(ne(b, s), hidden(what-first))`.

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

There is no arithmetic. A filter that reads a field its event does not have fails. A
constant can name only content with a plain name; things named with spaces (items,
places) are reached through tables such as `hidden`, which also keeps a pattern from
naming one sword or one person.

### 4.4 Fixtures

A storylet enters the pack with a fixture: a chronicle written by hand, the events it
must match at, and for each near miss the clause that must stop it. The story compiler
runs every fixture, so a pack with a failing one does not build, and a storylet without
a fixture that expects a match and one that names a near miss is refused.

```kdl
fixture "found-a-chest-empty" {
    event "opened" kind="chest-opened" day=1 { opener 1; chest 0 }
    event "late" kind="chest-empty" day=4 { finder 2; chest 0 }
    event "elsewhere" kind="chest-empty" day=5 { finder 2; chest 1 }
    expect "late" 2 1
    miss "elsewhere" at="opened"
}
```

Events are in chronicle order (`day=`, optionally `minute=`). A field is an id by
number or, for what the pack names, by name; a group is its members; a fact is its kind
and then its arguments; `because` lists direct causes by event name. `expect` names an
event the storylet completes at and may give the cast; any match elsewhere fails the
fixture. `miss` names the clause `why-not` must report for an event that nearly matches
(a stage's name, `unless <name>`, `tally`, or `episode` for an event an earlier episode
folded in).

An episode's fixture also holds its words, which the compiler tells and compares:

```kdl
    expect-lead "seen" "p1 took 20 col from p2 at Town of Beginnings on day 3, and p3 and p4 saw it."
    expect-why "seen" "It was not the first time: one theft by p1 before it, the first on day 1."
    miss-why "seen-much-later" from="habit"
    expect-outcome "seen" day=40 standing="open" "No answer from p2 has been recorded yet."
```

A fixture names people `p<id>`, and what the pack names by its name. `expect-lead` is required of every
episode: the words are in the diff. `expect-outcome "<event>" day=N standing="settled"|"open"|"lapsed" "<words>"` tells the card at that event as of the end of day N (the events after it
had not happened) and compares the ending and how the card stood; an episode that awaits something is required to prove all three standings.
`miss-why` is required of an episode that gives a precedent or a circumstance: it names a
correct match where the reason from that stage must not be told, because what it would
have rested on is another person's or another boss's.

### 4.5 Episodes and cards

A storylet with a `lead` is told as a card. A match says what was recognised; the card is
that match with everything attached as of the moment it is told, and is computed again
whenever it is told (`a2_analysis::cards`), never saved and never part of a match's
identity. A tab told at an earlier moment therefore gets the card as it stood then: a
sighting that had not happened is not counted.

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
| `title` | a noun phrase naming the parts, at least one |
| `lead` | the headline: one sentence with the who, what, where and when |
| `dek` | one sentence on why it matters; may end in `{outcome}` |
| `beat "<stage>" "<line>"` | a stage told as a stage, when it was found |
| `feel "<stage>" "<line>"` | the cost, told from a stage in the `feeling` phase |
| `why "motive"`, `"precedent"`, `"circumstance"` `[from="<stage>"]` | up to three reasons. A motive is the recorded reasons of the stage's event (the core's if no `from`), told only of a kind that records its own (it declares `decided-by`, or its frame is `chose`, `answered` or `acted`), and told only if the digest has something to say. A precedent is an earlier event between the same people, a circumstance a state read through the events that made it; each is told when its `from` stage was found, and only as chronology |
| `why-gap "<words>"` | what the record lacks. Required unless a precedent or circumstance is read from a stage every match has; then forbidden |
| `outcome "<stage>" "<line>"` | how it ended, by the latest stage found that has one |

Tokens: `{role}` or `{var}`; `{stage.place}`, `{stage.sentence}` (the stage's event as the
chronicle tells it), `{stage.time-of-day}`, `{stage.day}`, `{stage.<field>}` (any field of the
stage's event), `{stage.reasons}` (of a motive only), and for a folded stage `{stage.count}`,
`{stage.first-day}`, `{stage.last-day}` and `{stage.people}` (its roster); `{#stage.count one|many}`
(a count with its noun, "one theft", "three thefts"); `{a.gap b}` ("two days") and `{a.since b}`
("the next day", "three days later") between two stages; `{as-of.day}`; `{outcome}` in the dek. A
span `{?name|words}` is told only when something was found: a role, a stage, a field that is not
zero (`{?taking.amount|…}`) or a folded stage that found more than one event
(`{?seen.again|…}`). Anything that may be missing must be read inside such a span, and the
compiler refuses it outside. How a gap is said, how a roster runs over (`A, B and 3 more`) and
how the day is divided are the pack's `words { }` declaration (`content/rules/story/words.kdl`).

Cardinal refuses an episode that is flat, before any fixture runs:

- *the lead is concrete*: outside optional spans it names at least two of the story's parts,
  at least one noun that is no person (a place, an item, an amount, a boss, a count), and at
  least three distinct tokens;
- *the lead is not an event*: it is not the chronicle's sentence for any one stage's kind once names are
  taken out;
- *every role is told*: in the lead, the dek, a reason, a beat or an ending, and a required role outside
  every span; the title names a part;
- *a reason or a gap*, and a motive only where the kind records one;
- *causal words*: "because", "led to" and their kin only where a stage cites a cause with
  `because` or `directly-because` (rule 2), and never in a precedent or a circumstance;
- *the ending is complete*: a dek that tells `{outcome}` has an ending for a stage every match has;
- *good with only the core*: the checks above read only what is outside optional spans, so a card is
  as good in a world that has none of its optional stages as in one that has all of them;
- *golden words*: the fixture states the lead, and a reason from an optional stage has a fixture
  where it is not told.

A card that awaits something after its core says how it stood at the moment told: `outcome "lapsed"` and `outcome "open"` are required beside the
outcome of any stage after the core, so the card has an ending in a world where nothing came. `{x.span}` of a folded stage is the days its events run
over, first to last counted ("four days"). A role, or a variable, that only a stage bound may be told inside that stage's own beat, outcome or reason without a
span.

**The one ranked list.** `a2_analysis::cards::rank` tells every episode of a world as it stands and ranks
them once, in integers: the worth of the events it rests on (the core twice, the best twelve),
plus the storylet's weight and stakes kept as far as its episodes are rare in this world (the formula of
notability, §6.2, with the number of episodes of the storylet as `times`), all raised by a tenth for each of the
turn, resolution, aftermath and feeling phases found and a tenth for being explained.
Ties end in the ascending id of the core event. Episodes of one storylet and identity merge into the best. The rest
take the places of the chapters (the first three lead the front page, the next five have a chapter) and
then of the lines of what else was said (twelve), each surface telling at most two of one family and sending
the others down to the next. What no surface took is tier D, told only in lives and the people index, and says whether
the family limit or the want of room kept it out. `worldlab stories <RUN> --cut` prints what reaches some surface and
why the rest does not; `--cards` prints each card.

## 5. The runtime and its tools

`a2-story` holds the authored program (`ProgramDef`: domains, constants, schemas, tables
and patterns), the compiler checks and backward binding plan (`Program::build`), typed
events, `recognise`, `explain` and `why_not`. Of the workspace's crates it depends
on `a2-base` alone. Cardinal reads the KDL (`a2-cardinal build-story`) and builds a story pack
(`StoryPack`, magic `A2ST`, `STORY_FORMAT`) bound to the world pack's fingerprint.
`a2_analysis::stories` adapts a world's chronicle into typed events and tells matches in
their storylets' words (`Recognised`: matches, lines and per-storylet counts of
non-repeats). Nothing in `a2-analysis` or `worldlab` names a storylet: which storylets
a batch requires is the pack's `required` flag.

**Rebuild only.** Recognition runs over a whole chronicle, finished or in progress:
index events by kind and by the keys the plans use, then for each storylet walk its
trigger's events in order. Recognising a hundred-day world of two hundred people takes a
fraction of a second, against tens of seconds to simulate it. The semantics are written
so that an incremental runtime would give the same matches (a match depends only on
events up to its completing event; a tally latches), and none is built.

Worldlab compiles the story pack with every run, saves it as `story.pack` beside the
world pack and the derived matches as `story-log.bin`, and checks the pack's world
fingerprint on load. A story overlay starts with `pack "story"`; world compilation
ignores it, so trying a pattern leaves the world fingerprint unchanged.

**Cards and reach.** `worldlab stories <RUN> --cards [--storylet S]` prints each card as it reads, with its tier and score;
`worldlab stories <RUN> --cut` counts the matches and told lines that reach some surface (the page, a life story) and, for those that do not, says why
(budget, family cap, tier, merged into the card it stands behind, outweighed by the storylet's best match).
The page model there is the one the report is wired to: the cards of tiers A and B are chapters, the tab's lines of what else was said hold
a dozen, and the cards of tier C compete for them with the one line each storylet without a card keeps. `--cut` also counts the cards
that await something after their core by how they stand (open within the horizon, lapsed, settled).

**`explain`** (`a2-cardinal story-explain <tree> <storylet>`) prints the plan: the
trigger, each stage's access path and key, where each variable is first bound, the bound
on each choice, and the step at which each filter, link and negative stage is decided:

```
broken-commitment-refusal
  trigger  refusal    every event of its kind, in order  commitment-refused; binds a <- refuser; binds b <- proposer
  then     broken     direct causes of refusal           commitment-broken; b <- breaker; a <- wronged (distinct group members, max 49); c <- promise
  then     asked      events with promise = c            commitment-proposed, raid-announced; c <- promise
  unless   mutual     commitment-broken with breaker = a between asked and refusal
  unless   earlier    commitment-refused with refuser = a between broken and refusal
  cast a, b
```

**`why_not`** (`worldlab stories <RUN> why-not <storylet> [--bind VAR=PLAYER]...`) takes
a storylet and some bindings and answers, for every event that could have completed
it: matched, or the clause that stopped it where the search got furthest, with the
candidate that came nearest. For a tally it gives how far the key got (`3 of 5
distinct`). With no event of the trigger kinds it reports `no-trigger-events`.

**The authoring loop** is rule 1 in practice: run a batch; read biographies, the
chronicle and `why`; write the shape as a storylet in an overlay; run it over the saved
runs with `worldlab stories <RUN> --story <DIR> --overlay <FILE>` (no simulation is
repeated, because matches are derived); read what matched and ask `why-not` about what
should have; only then decide whether the simulation lacks a cause. The storylet enters
the tree with its fixture. `worldlab history|bio|sample|prose <RUN> --story <DIR>` tells
a saved run with a tree's current patterns.

### 5.1 The corpus

`content/rules/story/` holds 80 storylets in nine files and `words.kdl`:

| File | What it recognises |
|---|---|
| `words.kdl` | not storylets: the words cards are glued with (§4.5) |
| `observers.kdl` | the original six: `specialist-smith`, `information-broker`, `broken-commitment-refusal`, `recurring-party` (the one `required` storylet), `death-caused-career-change`, `hidden-location-three-hops` |
| `enrichment.kdl` | shapes of everyday life: a drunk promise kept, drink taken to in grief, three mourned, a chest found empty, the healer everyone went to, the room that fell vacant |
| `lives.kdl` | the shape of a life: heirs, homes and rent, books, errands, outings made up, a raid left before it went, a death in the boss's room before the lord fell or the company turned back, names worn for a week and lost, comebacks, vows and confessions |
| `intrigue.kdl` | `theft-exposed` (one episode per thief, however many saw and however often), thieves posted, friends who broke faith (the first time), rivals, and guild aims, offices, pacts, plots and halls. Guild meetings, votes and standing reviews are no storylet: a count of routine acts is a statistic (rule 8) |
| `nerve-tempo.kdl` | nerve and leadership: who broke in the boss's room after stepping through its door, held where others ran, turned fights, was pushed past and broke, was confided in |
| `relationships.kdl` | courtship, marriage, the breach of its vow (joined by the bond the wedding and the breach both record, the wedding's pair matched either way round), care, affairs and false accusations, reconciliation (the first mending after a confession), widowhood |
| `accusations.kdl` | an accusation to the face with the reply it was given, however often it was made; an accusation and the death of the one accused within the week, with what the death left (the widowing, the bed left to the one named, the mourners, a second marriage) read forward |
| `trades.kdl` | work done for other people's tables: a regular at a counter, a stall that became a house, an apprentice cook who opened a counter, a pupil who took pupils, the last meal at a host's table, a crop lost to blight and grown again, a brewer's casks carried on by the heir. Written from the chronicle kinds the counters, apprenticeships, gardens and breweries record, before saved runs were read for them: each is to be confirmed or dropped against a full-length batch (rule 1) |
| `cooks.kdl` | cooks and tables: `the-cook-everyone-waits-for`, eight different diners served a cook's named dish after it took their name |

The tallies latch: `recurring-party` is recognised on the day the same three people hunt
together for the eighth time. `low-risk-town-stayers` is not a pattern (rule 8) but the
`town_stayers` metric, which a full-length batch also requires.

## 6. Telling

### 6.1 The telling pack

Every sentence a reader sees that is not a name or a number comes from the telling pack:
the sentence of each chronicle kind, the named templates life stories, ties, outings,
threads and deaths are built from, the phrase for each reason, and how an offer
describes itself. `pack "telling"` files under `content/rules/telling/` declare them;
`a2-cardinal build-telling` compiles them into a `TellingPack` (`a2_content::telling`,
magic `A2TL`, `TELLING_FORMAT`) bound to the world pack by its fingerprint.

The simulation may say these words (a journal entry through `World::event_words`, an
offer's description) but nothing decides on them and nothing hashes them. A world holds
the pack beside its content (`World::telling`, set with `told_in` or `set_telling`),
outside the snapshot and the hash; a world with no pack tells an event as its kind's
name. So rewording never changes a world's fingerprint or its hash, which
`the_words_a_world_is_told_in_never_reach_what_happens_in_it` checks. A run directory
keeps `telling.pack`, and `--telling <DIR>` on `history`, `prose`, `bio` and `sample`
tells a saved run in the words a tree holds now, without simulating.

What stays in the world pack: names of people, places, items and creatures, scale rung
names, and anything a rule matches on.

- **`sentence "<kind>" "<words>"`**: one for every chronicle kind. Its `{tokens}` are
  the kind's roles and fields, the counted and optional forms of its numbers, and the
  few words every event can say (`{loc}`, `{reasons}`, `{value}`). `{?field, words}`
  tells `, words` only when the field is not zero; `{#field one|many}` gives the number
  and the noun that agrees with it ("1 fight", "2 fights"). An "a" or "an" before a
  filled-in noun is settled when the sentence is told (`a2_base::prose`), so `a {trap}`
  reads "an alarm wire".
- **Other wordings**: `sentence "death-2"` and on are further wordings of `death`; the
  event's id chooses among them, so a run of one kind does not read as one line said
  again and the same run reads the same every time.
- **`stakes=`** on a sentence: how much the kind puts at risk when it happens to someone
  (a life, a limb, a tie that turned), read by notability (§6.2).
- **`family=`** on a sentence: kinds of one family are the same story told again, and a
  front page tells at most two of one.
- **`template "<name>" { text "…"; many "…" }`**: a named line a teller asks for, with an
  optional counted form. `<name>-2`, `<name>-3` are other wordings, chosen by a key from
  the thing told (an event id, an outing), never by a random draw.

Cardinal refuses: a kind with no sentence; a sentence for a kind the world lacks, or
naming a token its kind does not record; a kind with two sentences; a template declared
twice or empty; a consideration without both its `reason-<name>` and
`reason-<name>-against` phrases; a template a teller asks for by name
(`telling::REQUIRED_TEMPLATES`) that is missing; an offer storylet whose `present`
template is missing.

### 6.2 Notability

`a2_analysis::notability::Reckoning` weighs every event once, in integers, and keeps the
parts so a sheet can say why a line was kept:

| Part | How it is reckoned |
|---|---|
| rarity | the kind's authored significance plus its magnitude curve, kept as far as the kind is rare: `weight × (limit + 1) / (limit + times)`, where `times` is how often the kind happened in this world and `limit` is one for every ten people |
| consequence | what followed: each event counts for its direct causes by a quarter of its own rarity part, and what followed that by half again, capped at twice the event's own weight |
| stakes | the kind's authored `stakes=`, kept by rarity the same way; how well known the people in it are, the first time each is in the record (capped); and a reversal bonus when a reason turns against a memory of the other |
| novelty | the first event of its kind, and half that for the last |
| closure | a promise kept, broken, refused, withdrawn or voided completes what its proposal opened |

The life editor, the history's threads, front page, people and gazette, the why view,
`worldlab prose` and `worldlab notable` read the same reckoning; `notable --explain`
prints one event's parts. Notable works (`a2_analysis::works`) and notable expeditions
keep rarity scores of their own, and the Monument lists every death in order.

### 6.3 Rules of telling

1. **Recognise, never manufacture.** Every sentence is a pure function of the chronicle,
   the packs and the saved fight records. Nothing here is read by the simulation, and no
   model writes the history.
2. **Judge against something.** A verdict on an outing or an arc of a tie compares what
   happened with what its people wanted, risked and what is ordinary in this world, in
   integers, and names the events that decided it.
3. **A figure is the point or it is behind the line.** Prose carries a count only where
   the count is what matters (a record, a first, a last); the figures live on the sheet.
4. **One thing, one teller.** A life, a tie and an outing are each said by one function
   and one set of templates, whether `bio`, `sample` or the history page asks. Mirrored
   and repeated events are told once by that teller, from the reader's side.
5. **Words are content.** A reader-facing sentence is a telling template, checked by the
   compiler; variety is authored wordings chosen by a key, so the same run gives the same
   page byte for byte. The history's records chapter is the exception still in Rust (§8).
6. **A line most lives could be told is told of none of them**, unless it is the only
   thing true of a life. The life editor ranks a line by how many lives hold its kind
   before its notability.
7. **Silence is allowed.** A sparse life gets a short honest sheet; nothing is padded.
8. **Every sentence has evidence.** A told line carries the events it rests on. A line
   told from a person's own running totals (`BiographyLine.tally`) and a paragraph that
   is a count over the run are marked as such and need none. `worldlab prose` holds the
   page to this and to the other measures of worldlab.md's `prose`.
9. **Derive before recording.** If the chronicle, the commitments or the outing record
   already hold a fact, the teller reads it there; a schema grows only for what cannot be
   derived or what a storylet must read as a typed field.

### 6.4 The tellers

- **Lives** (`a2_analysis::biography`): an opening on who the person was; at most twelve
  lines, chosen as worldlab.md's `bio` describes, a line that rests on the one before it
  joined to it as one sentence with its "because"; the lines cut into at most five
  chapters at the life's turns (a change of career, a book read, a break or mending of
  nerve, a grief); and, for the living, a closing on where they stand. Recognised
  storylet lines join the candidates.
- **Outings** (`a2_analysis::outings`, `verdicts`): each ended outing gets one verdict
  (`triumph`, `good-day`, `paid-for`, `narrow`, `rout`, `disaster`, `wasted`,
  `uneventful`) reckoned from its tally against the party's and the world's ordinary, its
  defining beat, and its purpose from the leader's last intention before setting out.
  Raids are named for how they ended and open their sheet with their story.
- **Ties** (`a2_analysis::tie_tales`): a tie is a sentence about two people with an arc
  (`steadfast`, `soured`, `mended`, `owed`, `one-sided`, `rivals`, `estranged`,
  `bereaved`, `brief`), how they met, the act it turned on and where it stands.
- **Episodes and threads** (`a2_analysis::episodes`): the history is grouped once, from the
  final world, by a pure core over a small event type and a per-kind rules table (the world
  only fills them in; `episodes/world.rs`). An *episode* is a scene: events joined only on
  tight edges, in two passes. The recorded edges come first: one outing at one place, a
  cause at the same place, one promise within a day. Then the two that bridge gaps in the
  record: one person, place and minute, and the aftermath of a death (grief, wakes, heirs,
  a dead reader's lost books) within `AFTERMATH_DAYS`. `worldlab episodes` prints how often
  each edge was needed and each kind's cause coverage. Inside a scene a *fold* runs before
  any ranking or truncation: a crowd (one thing done by many, one place varying), a repeat
  (the same thing again), a mirror (two sides of one record), a series (the same thing
  again across the scenes of a story) and a story beat (a recognised story that replaces
  the lines it rests on). Kinds with no stakes that nothing followed are bookkeeping and
  appear only in the count of what else a scene holds. An event's `value` tells moments apart where the kind
  records which thing happened (a last straw, a boss's phase); a count does not. Beats are
  ordered by phase (why, how, event, cost, grief, change), then time. A *thread* joins the
  scenes of one subject (a person, a pair, a place or a band) within a window; a death is its
  own thread.
- **Told once** (`worldlab`'s `report/told.rs`, `deaths.rs`, `threads.rs`): the grouping and
  one card per death are built once per run and held by every tab, which only slices them by
  its stretch. A death is told by one teller, a card: the headline once with clock and
  place, why (only a wrong belief or a purpose), how, cost, grief as one crowd beat (the
  count with one link to the roster) and change. The chapter, the Monument row, the
  Records line and the death sheet say the same card, so a mourner count never differs. The
  other shapes (theft, a liaison, duels, a founding, a march on the lord) are cards of the
  same shape: a header with where, when and who, the turning point first, then up to five
  dated beats with a day said once, and the rest as a count in one sentence. A title names the turning
  point's subject, is unique inside a tab and equal in every tab. A told-once ledger passes
  through the surfaces in order (deaths, cards, front page, people, meanwhile, gazette,
  records, the notable lists): what an earlier surface told, a later one links and does not
  retell. The front page pins each floor's fall with what it cost and takes headlines whose
  turning event carries stakes; the Records open on the single most notable fact.
- **Cards** (`a2_analysis::cards`): a recognised episode told as of a moment (§4.5), ranked in one list with tiers
  A to D, and what the report's pages make of each (`report/story_cards.rs`, wired in `report/threads.rs`). A card of tier A
  leads the front page, in its own words with a link to its chapter, and the fall of a floor's lord it tells is not pinned a second time. A card of
  tier A or B is a chapter, and the chapter is the card: a header of place, days and people, its lead, its dek, its dated beats, its reasons
  (or what the record lacks), its cost and its ending, resting on the events the card rests on and no others. A thread of the episode grouping whose
  turning point such a card tells is that card's and has no chapter of its own; a death keeps its own card, which a story's chapter links to
  rather than tells again. Two cards of one title are told by the day their core fell on, so titles stay unique in a tab and equal in every tab.
  A card of tier C is a line (its lead and dek) among what else was said, under the pack's heading for it (`also-this-stretch` among its
  words, "Meanwhile" where a pack says none); a card of tier D is told only in lives, by the storylet's `told` lines. Every event a chapter or a lead
  rests on is claimed, so the gazette and the lines that follow do not tell it again.
- **Deaths** (`a2_analysis::aftermath`): an obituary, what followed (who mourned, who
  inherited, who took the room, who changed course) and the Monument, every death in
  order.

## 7. What can go wrong

- **Patterns become a checklist.** Somebody tunes drink until grief is drowned in seven
  worlds of ten. Rule 1; a pattern's count is never a target on its own.
- **`because` stays hollow.** `worldlab health` reports, per kind, the share of events
  with a recorded cause and the share whose chain reaches a second link.
- **A storylet is noise.** A storylet told in more than a tenth of lives is rewritten,
  given a counted form or dropped; `worldlab prose` counts them.
- **A verdict says more than the record.** Each verdict and arc has table tests with near
  misses, as storylets have fixtures.
- **Earned recognition arrives by the back door.** A trait or role computed by reading
  matches would break rule 6; `a2-sim` has no dependency on `a2-story`.
- **KDL strains.** Many storylets of nested nodes may read badly. If their authors say
  so, that is the evidence a syntax is designed from.

## 8. Open

- **The chronicle cannot say some wanted shapes.** Shapes looked for and not writable
  until something is recorded: the angler's secret (a catch does not say its water), a
  vintage sold far from its cellar (a sale names its lot as a number, which a pattern cannot
  join to the laying down), a field hunted out (no event records a place's game running
  low), the book nobody would sell (a refusal
  does not name what was asked for as a typed field; it names its commitment), drowning
  grief as nights of drinking (no event for a night out), and a secret that got out (the
  slip records the fact's kind alone). Tried in saved runs and not seen, so not written:
  the empty chest sold, the feast before the raid, befriending a rescuer, turning away a
  deserter, a teacher of three; eviction followed by being taken in matched in over half
  of all lives and was dropped. Epithets, what enough people have come to believe of
  someone, are Renown's names, reckoned from deed beliefs ([RENOWN.md](RENOWN.md)), not
  storylets.
- **Cause readings in Rust.** The biography still reads three causes itself: a career or
  trait turn and what it followed, and a death or close call after acting on something
  untrue. They are the next to become storylets.
- **Roles by position.** `a2-analysis` and `worldlab` still index `event.actors` by
  position in many places where a role name would do.
- **Words in Rust.** The records chapter of the history (`report.rs`: overview,
  beginnings, work and trade, consequences, nerve, exploration, ending) is still
  composed in Rust strings.
- **Telling not built, or partly:** a codex clause is said only the first time a thread is
  set in a place, never in a life; time of day is said only on a thread's stages, in a
  Rust string; reported speech exists only as quoted wordings of accusations, denials,
  confessions, refusals, mercy and surrender, not for tellings and rumours; by-lines
  appear only on the front page; kept fights are titled by their sides, not by their
  defining beat; `notable --cut` (what each surface dropped) is built for cards only, as `stories --cut`; mirrored
  events are told once by each teller, not collapsed in one pass; and each surface
  keeps its own bound rather than one list with per-surface budgets (cards are ranked once; the threads
  are not yet). Band names are
  drawn from a bank with no check that they are unique in a world.
- **Measurement.** No ten-seed batch at full length reports, for each storylet, the
  worlds it matches in and the lives it touches; `worldlab batch` could report lives
  touched so a storylet's ceiling is a metric.
- **Episodes, what is left.** The marches that came apart before reaching the door, and the death in the boss's room, are still not part of the
  card of the march that took it: a card's core is the event that completes it, and a march that turned back is a core of its own that no card
  tells. A raid's call records no boss, so a storylet can count the calls a leader sounded but not the calls on one boss; the raid sheet's "calls
  that mustered nobody" is still reckoned in Rust. The people index lists tier D cards by `told` lines only.
- **Not built, and what would bring each back:**
  - `earn` patterns (`sum` and `level` measures, `lapses-days`, the size of a group in a
    filter): hosting lifestyle traits and relationship roles as patterns, which needs an
    earned pattern to read only events its holder took part in.
  - Forward recognition (live threads): a reader, such as a director, that needs to know
    what is unresolved. See below.
  - The incremental runtime, and a conformance test between it and rebuild: recognition
    time measured as a problem, or a live observer.
  - Story composition (a match as a stage of another pattern): a wanted pattern that
    cannot be written over events alone.
  - Snapshot patterns and projections (`at` an event, a state): a wanted recognition true
    only while a state holds and not dated by an event, or the stage-and-`unless` pair of
    §3.5 written out in three patterns.
  - Arithmetic, optional values, units, named sub-queries, union, ordering,
    `first`/`take`, explicit evidence clauses, a syntax of its own: a pattern that needs
    one.
  - Randomness in recognition: nothing.

### Forward recognition, if it is built

Recognition here is retrospective. That is the limit Winnow was designed to remove
(Kreminski, Dickinson and Mateas, *Winnow: A Domain-Specific Language for Incremental
Story Sifting*, AIIDE 2021): a sifter that only sees finished shapes cannot say that one
is forming, so it cannot foreshadow or tell an expectation that failed.

The patterns already allow it. Winnow's condition for running a pattern incrementally
is that it be temporally divisible: an ordered kernel of event clauses, each constraint
attached to the clause at which it must hold. A staged storylet is that, and `unless …
between` is Winnow's `unless-event … between`. A forward runtime keeps a pool of partial
matches, each the bindings of a storylet's first *N* stages; each new event kills a
partial match it fits an `unless` of, forks and advances one whose next stage it fits,
and otherwise passes.

What does not carry over: a later stage must be found from an earlier one, so the
binding rule has to be checked in that direction too, and a stage of no kind reached
only as a cause has every event as a candidate; an `unless` between stages that are not
adjacent stays live across the stages between them; and "latest first" becomes a choice,
since a pool holds every way of reaching an identity until one completes. The cost is
the pool: `commitment-proposed` alone is recorded some hundreds of times a day in a
world of two hundred people, and each would open a partial `broken-commitment-refusal`.
A forward runtime would need from the first day one partial match per identity once its
cast is bound, a horizon on every storylet, and pruning by the world's own facts (the
death of a bound person first). Its gate: over a saved batch, a forward run completes
the same matches as a rebuild, and reports its largest pool beside recognition time.
