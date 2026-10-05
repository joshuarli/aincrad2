# worldlab: chronicle, inspection, experiments

`worldlab` is the first real executable of the project. It runs simulations,
reads their histories, explains outcomes, and compares rule sets across many
seeds. The game client comes much later; worldlab is how we find out whether
there is anything worth putting in it.

`make test` runs the complete Rust suite in the optimized `iteration-test`
profile with debug assertions enabled, followed by the TypeScript tests.
It inherits `iteration` settings and uses separate build artifacts, so switching
between tests and `make mvp` does not invalidate their caches. Overflow
checks remain enabled. `make check test` is the normal integration loop;
release timing and repeated-run determinism remain separate verification steps.

Native parallel calculations may read a frozen subjective view and retain the
existing utility and ID tie breaks. Current method scoring stays serial: its
small candidate batches did not improve loaded-host timings with two workers.
The native tools share a worker pool capped at four workers by default (or fewer
on a smaller host). Set `RAYON_NUM_THREADS=1` for serial work on a busy host, or a positive
higher count for larger batches. Nested independent work reuses that pool.
WASM calculates serially; event application stays in its existing order on both
targets.

`batch` compiles its content once, runs independent seeds concurrently, and
checks replay and duplicate runs concurrently. Seed logs, metrics rows and
verification errors retain the requested seed order. `cargo xtask determinism`
runs independent determinism-seed checks concurrently and prints the ordered result.
All seed jobs finish before the first error in requested seed order is returned.
Completed run directories remain after failure; aggregate results are written
only after every seed run succeeds.
Elapsed timing still includes host contention and worker overhead; release
acceptance timing should use one worker on an otherwise quiet host.

## 1. The chronicle (Tier 2)

The chronicle is the always-on record of significant things that happened. It is
compact, structured and canonical; prose is generated from it, never stored as
truth.

```rust
pub struct ChronicleEvent {
    pub id: EventId,
    pub time: SimTime,
    pub kind: ChronicleKindId,
    pub actors: Vec<PlayerId>,
    pub location: LocationId,
    pub reasons: Vec<Reason>,
    pub item: Option<ItemId>,
    pub commitment: Option<CommitmentId>,
    pub value: i32,
}
```

### Chronicle kinds (MVP)

| Area | Kinds |
|---|---|
| Life | death (with cause and the beliefs held about the place), near-death, trait shift, career change |
| Goals | goal adopted (significant only), goal abandoned, goal achieved |
| Discovery | first discovery of a location (global), personal discovery of a hidden place, boss pattern observed |
| Knowledge | lie told (simulation-only truth), misinformation consequence (bad info preceded harm), guide written, fact sold |
| Social | friendship formed, party formed/left/disbanded (when ≥ 5 hunts together), refused proposal (always when its reasons cite a memory), saved (by whom) |
| Commitments | every break and withdrawal (significance by stakes); created/kept for significant ones (raids, commissions, escorts, debts ≥ 200 col) |
| Economy | upgrade success ≥ +3, upgrade failure ≥ +4, item changed owner (unique items), weapon taken from the dead |
| Boss | raid formed, attempt (with attendance), retreat, deaths in raid, clear, last-attack bonus |
| World | run ended (reason, day) |

### Significance

`significance = base(kind) + f(magnitude) + rarity bonus (first of its kind in
the run) + participant weight (how many people know the actors) + reversal
bonus`. All weights are in content. A kind's optional magnitude curve handles
signed quantities; identity values such as career IDs have no magnitude curve.
Participant weight counts incoming relationships with nonzero familiarity for
each distinct actor at the inspected snapshot. A negative memory reason marks
a reversal. Scores are recomputed for inspection and never affect decisions.
In the MVP significance is used to rank biography lines and summaries; in
Phase 3 it drives what the game surfaces.

### Kept fights

Most encounters are fought and forgotten. One is kept when someone died in it,
someone was maimed, a raid fought it, or people did something to each other in
it; the weights and the bound on how many a run keeps are in the battle pack's
`bridge` block ([floor1.md §5](floor1.md#kept-fights)). A kept fight is the fight's
`Setup` and the digest of its final state: resolving the setup again under the
run's battle pack reproduces the whole fight, log and trace, and that is how
every reader gets them. Kept fights carry explicit chronicle event IDs, so a
biography or evidence entry can identify the fight without treating an event ID
as a chronicle array offset.

An attempt on the boss is a fight like any other and is always kept, as a kept
fight that names its boss ([floor1.md §11](floor1.md#11-the-boss)). The chronicle
events of the attempt (the attempt, each surprise, the retreat or clear, the last
attack) are among its event IDs.

A run directory holds, beside the world pack, the compiled battle pack
(`battle.pack`) and the narration pack fights are told with
(`battle-text.pack`); `run`, `batch`, `mvp` and `play` take `--battle-content`
(default `content`) and `--battle-text` (default `content`)
and refuse a battle pack that does not cover the world pack. Final run exports
include `fights.bin` (kept fights, boss attempts among them) as a typed Postcard
file alongside the chronicle; snapshots retain it. Saved run format 5 and snapshot
format 8 reject older directories, which hold the removed boss records. Existing
archived runs remain inspectable with their preserved executable.

### Separate stream: propagation records

For tracked facts ([knowledge-and-social.md §4](knowledge-and-social.md#propagation-tracking)):
`(time, learner, fact key, value, confidence, source)`, ~36 B each. Kept beside
the chronicle, not in it.

## 2. Commands

```
worldlab run      --seed 42 [--players 100] [--overlay x.kdl] [--day-cap 365] -o runs/s42
worldlab verify   runs/s42                 # replay from scratch, compare final hash
worldlab summary  runs/s42                 # the society at a glance
worldlab bio      runs/s42 <player>        # one biography
worldlab sample   runs/s42 --alive 5 --dead 5   # random biographies
worldlab player   runs/s42 <player> [--at d12]  # full state at a time
worldlab chronicle runs/s42 [--kind death] [--from d5 --to d9] [--actor 17]
worldlab item     runs/s42 <item>          # provenance
worldlab fact     runs/s42 location-exists "Hidden Hollow"   # propagation tree
worldlab rel      runs/s42 <a> <b>         # relationship both ways, memories, history
worldlab stories  runs/s42 [--storylet saved-then-betrayed] [--actor 17]   # observe matches
worldlab why      runs/s42 <event-id> [--deep]
worldlab trace    runs/s42 --player 17 --from d6 --to d7
worldlab batch    --seeds 1..20 [--overlay x.kdl] -o batches/base
worldlab compare  batches/base batches/hard-forest
worldlab bench    [--players 100,1000]
worldlab play     --as 17 --seed 42        # text client (protocol.md)
```

Player arguments accept an ID or a name.

### `summary`

End reason and day; deaths by cause, by zone, by day; career distribution and
transitions; wealth distribution (Gini); top 5 smiths by upgrades done; top
brokers by facts sold; the raids (attendance, kept/broken sign-ups, deaths,
outcome); recurring parties; the 15 most significant events.

### `bio`

Biographies contain noticeable turning points, with twelve beats as a display
ceiling rather than a target. A sparse life stays sparse. Routine hunting,
purchases, sales, conversation, equipment attempts, initial career assignments,
level progression and routine goal completion do not become biography lines.
Plain failed obligations and refusals need a supported consequence to become a
story beat. Minor trait drift needs an explicit link to a meaningful loss.

Deaths, close calls, boss encounters, rescues, hidden discoveries and recorded
consequences of losses receive emphasis. Career or trait changes appear with the
major event their recorded reason references. A refusal after a broken promise
keeps both events as evidence. A dangerous encounter can include its explicitly
linked misinformation evidence; minor damage receipts alone are omitted.
Recognized recurring parties, specialist smithing and information dealing retain
authored storylet treatment when the actual history supports those patterns.

A milestone uses its exact recorded event date. Date ranges are reserved for
recognized sustained story arcs; a range of routine receipts is not a story arc.
Each line describes the protagonist implicitly, with counterpart names kept in
roles where they matter. Narrative templates are authored for those roles;
rendering never deletes arbitrary name text. A recorded death needs one death
beat, without a second closing sentence repeating it. Surviving a shared floor
clear does not imply personal participation in defeating the boss.

Narrative causal language requires an earlier explicit event link or a stable
commitment reference. An earlier death followed by a career change is not enough.
Historical memory-ring slots are not resolved against the final relationship
snapshot. Personal retreat claims require the participants to be alive at that
event's chronicle position, even when a later party receipt still includes dead
members. Raw receipts remain inspectable. A life without significant events has
no fabricated story to fill the available space.

`--why` adds a short list of supporting event IDs; raw kind labels, reason weights,
belief coordinates and capture diagnostics belong to `chronicle`, `why` and
`trace`. Omitting a receipt from a biography changes presentation, not the saved
chronicle or causal inspection. Level progression is current player state; it is
not an event in the biography, including when an older saved chronicle contains
level receipts.

For example, when supported by recorded events:

```
Haru (17)
Days 2–6 · Kept returning to the hunt with Mei and Taro.
Day 9 · Refused Ren's proposal, citing an earlier broken promise.
Day 14 · Changed profession to smith after Taro's death.
Day 33 · Withdrew from the floor boss encounter.
Day 41 · Died in Boss Room.
```

`BiographyIndex` indexes player events and recognizes story patterns once per run,
then exposes structured lines with text, time bounds and complete evidence IDs.
Newly compiled content packs include `biographies.kdl`; biography presentation
requires those authored templates. This requirement changes presentation content,
without changing protocol types or saved world state.

## 3. `why`

**Shallow (Tier 2 only):** the event's stored reason codes, rendered, plus the
chain of linked events they reference (memories point to events; beliefs point to
sources and propagation records). Example: why did the first raid lose people
in phase 3?

```
event 8812: raid retreat (d33) — 4 deaths in phase 3
  prepared pattern(phase 3) = Talwar  (conf 830)
    ← briefing: Kana (beta, Innate, 850) shared at raid meeting
  truth(phase 3) = Nodachi
  surprise multiplier applied to 6 exchanges
  deaths: Taro, Rin, Gou, Asahi
```

**Deep (`--deep`, Tier 3):** loads the nearest snapshot before the decision,
replays to it with tracing enabled, and prints the full scoring table of the
decision: every candidate (goal, method) or (keep vs break), every consideration
term, the inertia bonus, and the winner. The replayed day must arrive at the
run's next stored snapshot hash, or the trace is refused.

## 4. `trace`

Replays a window with tracing on and prints every decision a player made in it:
candidates, terms, winner, the resulting turn, and the resolver outcomes.
This is the main debugging tool for cognition.

## 5. Provenance and propagation

- `item` prints an item's full history: created (vendor, quest, drop, boss),
  every upgrade attempt and by whom, every owner and how they got it, kill count,
  notable fights, the death of owners.
- `fact` prints the propagation tree of a tracked fact: the root (observation,
  beta innate, guide), every hop with time, confidence and channel (tavern,
  message, sale, guide), and where wrong values entered and were corrected.

## 6. Batch experiments

`batch` runs N seeds with a content configuration and writes per-run metrics
to CSV plus the run directories (Tiers 0–2, including daily and final snapshots).

`compare A B` prints, for every metric, the distributions side by side, the
median difference with a bootstrap interval, and flags metrics whose change
exceeds noise. Seeds are paired (seed k in A vs seed k in B), and keyed RNG
streams make paired comparisons meaningful.

### Standard metrics

| Group | Metrics |
|---|---|
| Outcome | end reason; clear day; deaths (total, by cause, by zone); failed attempts |
| Combat | regular-encounter participant attempts/deaths by level difference and initial group size; death rate; participant victories by starting level |
| Society | career distribution; career changes/agent; town-stayers; recurring parties; friendship count |
| Economy | Gini; upgrades by player smiths vs NPC; median weapon plus of raiders; debts created/defaulted; material price spread |
| Knowledge | hidden hollow knowledge share by day; median hops; misinformation-caused harms; lies; guides written/sold |
| Commitments | created/kept/broken/withdrawn by kind; raid attendance rate |
| Cognition | voluntary intention switches/agent-day; median intention duration; share of time career-aligned; method 5-gram diversity |
| Cost | wall time; decisions/sec; beliefs/agent p50/p99; edges/agent; chronicle bytes/agent/day; snapshot size |

Combat calibration uses passive counters rather than reconstructing encounters
from filtered chronicle events. `encounters.band.<difference>.group.<size>`
contains `attempts`, `deaths` and `death_rate_permille`, where difference is each
participant's pre-fight level minus the encountered monster's base level and
size is the initial living group size. This is neither the location maximum
nor its weighted characteristic danger. Every initial participant counts once
per regular encounter, including deaths, flights and losses. Boss
combat is excluded. `victories.starting_level.<level>` counts winning
participants still on the field at their level before encounter XP is awarded.
`encounters.fought` and `encounters.kept` count fights and kept records;
`encounters.flights` counts people who left a fight still going and
`encounters.rescues` people who went down and were brought back.
`injuries.permanent`, `injuries.serious` (severity 2 or more, will mend) and
`injuries.light` count wounds the living carried out of encounters;
`players_carrying_permanent_injury` is how many carry one at the end.

Misinformation metrics count distinct injured player/episode pairs with actual
positive HP damage. `misinformation_caused_harms` is a conservative lower bound:
a recorded fact used for the selected current action was wrong against truth at
action start, or a boss attempt was made on a plan that was wrong about a phase the
fight reached, in which case what the fight cost each member is laid to that plan.
Merely holding a wrong belief, a future plan assumption, a plan wrong about a phase
never reached, or lacking a briefing does not establish attribution. This evidence is not a counterfactual estimate of all
avoidable harm, and selected-step instrumentation is not exhaustive read coverage.

`misinformation_injured_episodes` counts all injured pairs;
`misinformation_harm_attribution_unknown_episodes` counts injured pairs without
an instrumented decision context. A later direct boss proof can resolve that
unknown attribution. `misinformation_recorded_context_coverage_permille` is
`(injured - unknown) / injured` in permille,
available when at least one episode was injured. Diagnostic wrong-belief-use and
unknown-attribution events stay out of controller journals, outcomes and
biographies; an actual attributed harm can appear in a biography.

## 7. `bench`

Fixed-seed timing runs for the cost metrics above. Results append to
`experiments/bench.csv` so regressions are
visible across commits. The MVP gate is < 5 s per full 100-player run native;
the 1,000-player row is informational.

## 8. Evaluation

The MVP's go/no-go ([README.md](README.md#success-criteria)) is decided here.

### Biography review

For 10 seeds: `worldlab sample <run> --alive 5 --dead 5`. For each of the 100
biographies, grade 0–2 on:

| Criterion | Question |
|---|---|
| Distinct | Could this be swapped with another sampled life without anyone noticing? |
| Coherent | Do the chapters follow from each other? |
| Relational | Did specific other people change this life? |
| Epistemic | Did what this person knew (or wrongly believed) change it? |
| Material | Did money, items or skills shape it? |
| Persistent | Are there multi-day pursuits, not just reactions? |

Pass: median total ≥ 8/12, and < 10% of biographies score ≤ 4.

### Optional blind lineup

Model-driven external life trials and this comparison are optional research,
not MVP verification requirements. External-controller verification instead
uses deterministic scripted inputs and input-log replay to the same hash.

Run seeds with 2 LLM-controlled players each. Present a reader with 10
biographies (2 LLM, 8 heuristic, matched for survival) without labels. If the
LLM lives are reliably identifiable as *richer*, the heuristic cognition is
missing something; the transcripts and decision traces of both are then
compared to find out what. If they are indistinguishable, that is strong
evidence the cognition works.

### Emergence checklist

Each item of the checklist in [README.md](README.md#success-criteria)
is an **observe storylet** ([STORYLETS.md](../STORYLETS.md)) — e.g. "a refusal
whose top reason is a memory of a broken commitment by the proposer" — so the
checklist is computed, not eyeballed, and the same patterns later become story
beats in biographies and in the game.


## 9. One-run world history

`make mvp SEED=1 PACK=floor1` builds the iteration-profile worldlab executable,
archives that exact executable before running it, and runs one simulation through
its ending or the 365-day limit. It writes a fresh `runs/mvp.*/` directory with
the compiled content, snapshots, input log, metadata and `history.html`. Open the
HTML directly in a browser: its styles are embedded and it needs neither a server,
a network connection nor a paid model call. The iteration profile keeps this
presentation loop quick; it does not certify the release performance gate.

The equivalent CLI is:

```sh
worldlab mvp --seed 1 --content content --day-cap 365 -o runs/my-world
worldlab history runs/my-world -o runs/my-world/history.html
```

`mvp` invokes the simulation once, saves it, then renders that completed run.
Repeated mentions share one entry in the page's library,
so each referenced player biography is generated once per report.
The report lists the ten strongest players by cumulative XP, including fallen
players, with ascending player ID breaking ties. The section names stand in a slim
column beside the story, fixed while the page scrolls, with the section being read
marked; a narrow window turns it into a bar along the top. The seed is in the page title
and nowhere else: the page says nothing of its own making. A sheet shows only what
says something new: a kind line is not said again as a fact, a fact the heading or the
table beside it already gives is left out, and what is empty (an empty pack, no
injuries) is not mentioned.

Every entity in the prose (player, place, boss, creature, item, recorded fight) is a link,
battle logs included, and every term of the game is one too: a status, a wound, a body
part, a gauge, a stat, a damage channel, a weapon family, a technique and its tells, a
piece of equipment as a fight knows it, a kind of combatant, a doctrine, a skill, a kind
of fact, a career, a boss pattern, and the report's own words (level, col, last blow,
damage dealt). An
entity link is underlined in its kind's colour; a term has a dotted rule and a quiet
tint by its family, so prose stays readable with many of them in it.

Hovering or focusing any of them shows a small tooltip: what kind of thing it is, its
name, and what its sheet opens with, links and all. Once shown, a tooltip ignores
closing for two seconds, which a small ring in its top-left corner counts down, so the
pointer can cross the gap to it; after that it stays for as long as the pointer is on it
or on the term it describes, and closes when it is on neither. A term inside a tooltip
opens a tooltip of its own beside it, and can be clicked. A tooltip works on mentions
inside an open sheet as it does in the story, and is announced through
`aria-describedby`; Escape closes a tooltip before it closes a dialog. Touch has no
hover, so a tap goes straight to the sheet. Clicking opens the full sheet as a floating
dialog. Dialogs stack: a link inside a sheet opens another on top, a step down and to
the right, and the one beneath is left exactly as it was. Escape, the close button and
a click on the dimmed surround each dismiss the topmost only, and focus returns to the
link that opened it. A link to something already open returns to it instead of opening
it twice. While a dialog is open the page behind is inert and does not scroll. The
address names the topmost dialog, so `history.html#p0` or `#e12` opens that sheet
directly.

Each entry is rendered once into an inert `<template>` library with its tooltip text,
however often it is mentioned, and a mention carries only its key, so file size grows
with entities and terms rather than with mentions.

### The codex

`report/codex.rs` is the one place that names and explains a term. An explanation is
derived from the compiled packs the run was saved with, never written per entry: a
status says how long it lasts and how it stacks, what it changes, what it does over
time, and then everything in the pack that causes it and everything that ends it; a
technique gives its timings, cost and effect and what each of its tells looks like and
when; a gauge its maximum and drift, then the statuses its thresholds hold. What the
opening paragraph says the rows below it do not say again. A pack with more of anything
is explained without a change to the report. Only what no pack defines is worded by
hand, in three tables at the end of that file: the engine's own notions (margin, graze,
precise hit, posture), the roles the engine gives the gauges and stats it knows by
role, and the report's vocabulary. Those take their numbers from the pack's rules and
the world's tuning.

Explanation text is written once as prose that knows which of its words are terms.
Words it does not mark are read too: any status, wound, gauge or stat a passage names
is linked, outside what a telling quotes, and the entry being written does not link to
itself. Techniques, weapon families and body parts are named in ordinary words and are
linked only where the explanation says which it means. Chapters, standings, lives,
entity sheets and fight sheets all name terms through the same call, so a term reads
and opens the same wherever it appears. World things and their fighting counterparts
point at each other: a monster's sheet links the kind of combatant it fights as, an
item's the weapon or armor it is in a fight, and back.

### A player's sheet

A player sheet holds key facts, slotted skills, injuries carried, what kinds of fact
they hold beliefs in, the life story as a dated timeline, the equipment they have on
(weapon, armor and a made part if worn: what else they own is not equipment) and their
pack when it is not empty.
Significant battle beats in a life story or chapter show a fight chip (kind and
result).

### A fight's sheet

A kept encounter opens as a large dialog, four fifths of the window wide and scrolling
inside; its heading names what it was against and its kind line the kind of fight and
the day. At its head is the battle summary: the result and where, how long it ran, whose
blow felled the last to fall; then one row for every combatant on every side, those the
fight's script brought in mid-fight included, with vitality at the start and the end out
of its most, how they left (alive, down, dead, fled, yielded), damage dealt and taken,
and kills; then, for every combatant who struck, was wounded or had a status put on
them, one row of who did what to whom: the techniques they struck with and how many of
those landed, the wounds they took (part, wound, and who or what left it), and the
statuses put on them (and by whom, or by a wound's own effect, or as a gauge ran out).
A status someone chose for themselves is not something done to them. Vitality and kills
are the re-resolved outcome's own. Damage is added up from the log as the engine counts
it, a blow counting for what its target had left; if a pack ever lets vitality change
between blows unannounced, the summary says its totals do not add up rather than
pretending they do.

Below the summary: who went in (expand one for how much strength they had left, their
thresholds, the draughts they brought and old wounds), then the fight as the battle
narrator tells it from the record resolved again: a headline, a summary, and the
blow-by-blow in exchanges, switched in place. A blow that wounded opens onto its own
calculation (margin, guard, armor, wound) taken from the engine's trace, never
recomputed. The blow by blow also says what each blow did, from the events its sentence
accounts for and in the sheet only: the narrator's words are never changed. Where a
sentence tells one landed blow and ends on whatever was struck, its outcome continues
the sentence ("... clouted the Kobold Lord's left arm for 6 blunt damage, leaving it
staggered.": the vitality that blow delivered, in the damage channel's own name, and
the statuses it put on its target, "leaving them" when the status reads as a state and
after a semicolon when it does not). Any other sentence (a miss, a fall, a run of
exchanges, a status of its own) keeps its words and is followed by a muted tally of the
same kind ("6 pierce · shaken"), or nothing when nothing was dealt. Damage that no
sentence accounts for, such as a venom ticking, is said between the blows it fell
among, so the damage shown in the blow by blow adds up to what the summary table
counts. A boss attempt has the same sheet: its chip reads "Boss battle" (or "Raid
battle" when a raid fought it), the boss is named rather than counted, and the telling
carries the turns the fight took (the lord drawing back behind his guard, his sentinel
arriving, the long blade drawn, the tail broken, whose blow ended it).

Inside a fight's telling every entity and every term is a link: the headline, the
summary, the blow by blow and each opened calculation. The narrator marks which words
name a combatant, a kind of creature, a piece of equipment, the maker of one, or a term
of the rules (a status, wound, part, technique, gauge, stat, channel, tell, or one of
the engine's own notions such as a graze), and says nothing about pages; the report
decides what a mention becomes. A fighter is a player link; a creature, the boss or its
guard is a link to a creature sheet; a weapon or armor that went into the fight is a
link to that very item through the key the bridge gave it, or to its kind when no piece
is known; what exists only in the battle rules, such as a creature's natural weapons,
opens the codex's entry for it. Only the name is the link: "the", an ordinal, a
possessive and pronouns stay plain. Authored prose often tells a thing without naming
it ("the venom took hold"), so each step of the blow by blow also carries, as small
tags beside it, the techniques, statuses and wounds in the events it accounts for that
its words do not name. Rendering a telling with no resolver gives exactly the text it
always gave. Life stories link the players and places they name, and the lines taken
from a fight link what the fight's telling does. Titles are attributes and cannot hold
links; a term's tooltip is read from its sheet and so has them.
Repeated evidence for the same fight produces one chip per biography line and
per chapter. Routine fights have no retained battle
detail. XP and levels come from the final body state; the chronicle contains no
level-up events.

Presentation lives in `crates/worldlab/src/report/`: `style.css` is the design
system (scales, then light and dark color roles, then components; XP tiers,
podium medals, item rarity and families of term are roles too), `app.js` is the one
small embedded script, `sheets.rs` renders mentions and the library, `codex.rs`
explains terms and `fight.rs` builds a fight's sheet and summary. The script knows
nothing of kinds: a mention names a key and the library holds one entry per key. The
page follows the reader's color scheme and reduced-motion preference, reads as plain
text without the script, and prints without dialogs or tooltips. No external assets
are used.

`history` only reads a saved run; it does not simulate or replay. Read-only
presentation works with any build whose pack and snapshot formats are compatible.

The narrative targets roughly 1,000 words for a developed world. A sparse or
short run produces a shorter history instead of generic padding. Chapters connect
named players, recurring hunting companions, equipment work, information sales,
explicit consequences of broken commitments and deaths, discoveries and the
actual boss outcome. Career labels alone do not establish specialization. The
selector reuses observe detectors and authored significance, chooses a
representative cast per pattern, and deduplicates overlapping evidence. Meaningful
recorded losses, economic activity and exploration provide context even when no
checklist pattern occurs. Routine action lines and internal consideration IDs
remain outside the main narrative.

The ending states what happened, including a stalled or still-running boundary.

An independent memory audit can replay the preserved run with passive allocation
instrumentation:

```sh
cargo run -p a2-worldlab --features memory-audit -- audit-memory runs/my-world
```

This replays the run, requires the saved final hash, and writes
`memory-audit.json`. The result measures an instrumented
peak conservative bound on owned state, excluding chronicle backing, allocator
overhead, fragmentation and temporary allocations. It makes no speed claim.
The audit is separate from `make mvp`'s single simulation.
