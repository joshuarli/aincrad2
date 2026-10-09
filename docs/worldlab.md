# worldlab: chronicle, inspection, experiments

`worldlab` runs simulations, reads their histories, explains outcomes, and
compares rule sets across many seeds. `cargo run -q -p a2-worldlab -- --help`
lists every command and flag; this document says what each does.

`make test` runs the suite in the optimized `iteration-test` profile (debug
assertions and overflow checks on; separate build artifacts from `make run`).
Release timing and `cargo xtask determinism` are separate steps; Makefile
targets are in [STRUCTURE.md](STRUCTURE.md#6-makefile).

A simulation run is serial. The native tools use scoped standard-library workers
for independent work: `batch` runs its seeds and its replay and duplicate-run checks
concurrently, and `cargo xtask determinism` its seeds. Workers are capped at four
by default (or fewer on a smaller host); `A2_WORKERS=1` gives serial work on a busy
host. Nested independent work runs on its current worker. Batch compilation shares
immutable `Arc<Content>` and `Arc<BattlePack>` packs across its seeds.
Results keep seed order, all seed jobs finish before the first error in seed
order is returned, completed run directories remain after a failure, and
aggregate files are written only after every seed succeeds. Release timing
should use one worker on a quiet host.

## Campaign health and experiment matrices

`worldlab health RUN|BATCH [--json]` reads verified saved runs and writes
`health.json`. It reports clear counts and uncertainty, successful clear-day
distributions, casualties and skill ranks at recorded floor clears, current raid
shortfalls and fishing yields. New saved native campaigns also expose first rank
attainment and learning sources, subjective route milestones, preparation losses,
recovery/exposure time, actual fish/meal flows and consumed benefits. Missing
clears have no clear-time rank observation.
Dead players' retained proficiency is labeled as measured at death. Actor IDs in
rank lists lead into `player`, `bio` and `trace`. Current readiness and cumulative
refusal counts do not reconstruct the first historical failure.

The current campaign configuration is 1,000 initial players, floors 1–3 and day
caps 7, 14, 30 or 180 without an exercise profile. Reports label other populations,
scopes, caps and profiles noncanonical; saved metadata cannot establish overlay
or authored-start provenance. Targets are Floor 1 by day 7 in about 90% of seeds,
Floor 2 by day 14 in about 75%, and Floor 3 by day 30 in about 90%, with 180-day
confirmation on fresh seeds. At the Floor 1 clear, about 2% of initial players
should be distinct living rank II-or-above qualifiers (roughly 20 of 1,000), with
rank V effectively absent. Rank reports retain `target_initial_share_milli: 20`
and `canonical_target_people: 20`; `target_people` scales the 2% reference to the
saved initial population, rounded down for a fractional person. This reference
does not set an acceptance tolerance or make a diagnostic population canonical.
Clear coverage and target labels alone do not establish a sound clear or marker
acceptance. See [the balance contract](TUNING-DESIGN.md#1-balance-contract).

Each seed's health report also carries `meals`, read from the passive capture's `Eaten`
records: every serving eaten or drunk with where it came from at that moment (shop, cooked by
a named person and whether it was traded, starting stock, loot, found, or unknown). It reports
the whole-capture split of food servings (drinks apart), the person-cooked share, weekly
windows, trailing seven-day readings on days 7, 14, 30, 60, 90, 120, 150 and 180 (a run that
ended earlier has no reading for a later day), cooks by place, the cooks' proficiency, empty
pantries at each checkpoint, cooking minutes against all captured actor minutes, the fed share
of person-days and who was hungry, and where col came from and went. The capture follows a
serving through trades without extending the lot system, so ordinary meals have a maker on
record whatever the lot bounds are. The economy marker "Meals eaten that a player cooked"
reads the same records over the trailing seven days. `experiments/longevity.kdl` turns off the
run's end at the highest floor's boss so the world can be read to its day cap.
`meals.carry` counts the cooked servings held outside an open sitting in the final world and at
every checkpoint (none, by the carry rule), the servings lost uneaten, and the departures from a
safe place with the shares that went fed and that carried food that keeps. `meals.hungry_profile`
says who is hungry at each weekly checkpoint (where they stand, what they hold, what they have):
a reading for working out why, not a marker. No shop sells a cooked dish in the shipped content (the compiler refuses one), so the
reading is of a world that feeds itself by cooking.
The tuning trace records a `harmed` event whenever someone is made ill by a double, a raw thing that carries a
hazard, or a step of preparation gone wrong (who, what, whether they held the harm as knowledge, and which of the
three it was). The balance reader "Poisonous raw ingredients eaten by mistake, and who" (section What it costs,
days 7, 14 and 30) reads those over the trailing week with the beliefs at the day and the run's tallies; it is a
watch row and reports unread where the capture does not cover the week.

Health report **format 2** adds `balance` to each seed and the batch, while retaining
the earlier observations and error coverage. Its registry prints every gate and
watch row in [Balance markers](BALANCE-MARKERS.md), in authored table order, at days
7/14/30 or floor clears 1/2/3. Each seed row names its section, marker, checkpoint,
gate/watch `class`, normative `band`, integer `numerator`, `denominator` and
`value_milli`, observation `status` and band `review`. Shares use 1,000 milli-units
per whole; counts, ratios, levels and elapsed days use 1,000 milli-units per unit.
The actual `observed_minute`, `early_completed` flag and `caption` label an early
completed campaign's final state when it substitutes for a later day. A stall or
truncation never supplies that substitute.

An implemented reader with missing run evidence reports `status: unobserved`, a
null value and a reason. A missing reader reports `implementation: pending`;
failed or missing runs report `implementation: not-evaluated`. Missing gate
readers make `gate_reader_coverage_complete` false. Unknown markers, duplicate
rows, malformed values and invalid checkpoints fail the saved observation.
No unavailable gate is counted as met. A sampled route timestamp whose bounds
straddle its deadline has `review.status: uncertain`. A nonapplicable `n/a` column
has `review.status: not-required`. Watch bands requiring an unsupported comparison
retain the band and report `review.status: unsupported`. Material-price spread
checks each seed's minimum and maximum, rather than treating a scalar maximum as
proof that every material meets both bounds.

Batch rows show `median_milli` among observed seed readings, their values and
observed/unobserved requested counts, plus met/miss/uncertain counts.
Per-row `seed_readings` retain the original numerators, denominators, values and
absence reasons; a median has no invented pooled numerator or denominator. Failed,
invalid, pending and missing requested runs remain in the unobserved count and
`non_met_requested_seeds`. An unknown requested seed set retains null requested
counts. Per-material band comparisons remain per seed; the batch scalar median
cannot establish both material bounds. The report labels its purpose as a B0
baseline and evaluates no stage acceptance. Three seeds smoke-test the readers
and judge no stage. Older runs lacking daily checkpoints or the required passive
records retain explicit evidence gaps.

`health` loads existing verified daily checkpoints from day 0 through the lesser
of day 30 and the observed horizon, reusing its verified passive trace. This may
retain several gigabytes for a 1,000-player seed; seeds are assembled sequentially.
An exact daily checkpoint takes precedence over a final world at the same minute:
the checkpoint precedes terminal cleanup, which can void pending promises and
close commitments without moving the clock. This preserves the same day-prefix
reading at shorter and longer caps. The final world is a fallback when no exact
checkpoint exists, or when an early completed campaign supplies a later day.
Health performs no replay. Present but corrupt checkpoints fail verification.

New `run`, `world`, batch and matrix artifacts contain `tuning.bin`, a passive
event stream with a separate format version, checked frames and a final record
bound to the run's code, pack identities, seed and outcome hash. It captures all
resolved encounters, including ones omitted from retained fight histories, plus
learning, skill-slot resets, authored skill losses with causal receipts, observed
activity starts/ends and consumed effects. Trace format 2 also certifies passive
service-use, actual sleep location, waiting and decision capture; legacy format 1
does not certify that these records exhaustively cover a window.
Daily drains bound the simulation's transient buffer. This adds no causal state
or snapshot/protocol change. Existing directories remain readable and label
missing trace measurements as unavailable. The external text client currently
does not write this stream. Trace resume is not implemented.

`health` separates mechanical failures from behavioral review candidates.
Candidates include sustained rewarding weak-monster farming, prolonged idle
waiting without sampled recovery context, repeated action refusals, unusually
large instantaneous learning and early authored rank V. Evidence names actors,
time windows, fights, actual rewards, effective group-adjusted danger and activity
diversity. Detection thresholds are explicit report policy; they change no
simulation rule. `requested_runs_complete` describes valid run coverage, while
`trace_evidence_complete` requires captured evidence without detected mechanical
failures; neither field means balance acceptance. A review candidate is not proof
of an exploit. Recovery day
marks and current career/injury context help interpret specialization. Route
states sampled daily carry timestamp bounds; exact chronicle and XP milestones
are labeled separately. Engine battle ticks are separate from world activity
minutes, and known vendor margins are separate from full net income.

`worldlab matrix PLAN.json` runs one baseline per seed plus named candidates.
See [the campaign example](../experiments/tuning-campaign.json). A strict JSON
manifest accepts `output`, `content`, `battle_content`, `battle_text`, `players`,
`floors`, `day_cap`, `seeds`, `jobs` and `variants`. Defaults are `content` for all
three source paths, 200 players, three floors, 180 days and one worker. Output,
explicit nonempty unique seeds and at least one candidate are required. Paths
resolve from the invocation directory. Each candidate names `name`, optional
`overlays`, optional subsystem `disable` names and at most one scalar
`changes: [{"parameter": "selector", "value": integer}]`. Combine authored
overlays for multiple scalar changes.

Candidates compile before worlds start. `jobs` bounds concurrent independent
worlds; results retain manifest and seed order. Each variant saves ordinary run
directories and batch metrics, requested seeds and `health.json`. `matrix.json`
holds identities, statuses, paired effects and coverage; per-seed `job.json`
preserves execution, panic and invariant failures. Failed jobs are excluded from
paired effects and remain visible in requested completion coverage. An incomplete
matrix exits with an error. Existing output directories are rejected. Resume and
memory budgets are not implemented. Concurrent wall times are unsuitable for
performance acceptance.

## 1. The chronicle (Tier 2)

The chronicle is the always-on record of significant things that happened. It is
compact, structured and canonical; prose is generated from it, never stored as
truth.

An event (`ChronicleEvent`) has an id, a time, a kind, the actors, a location,
reasons, an optional item and commitment, and an `i32` value. A kind is authored in
`content/rules/world/chronicle.kdl` with a base significance and a text template.

### Chronicle kinds

| Area | Kinds |
|---|---|
| Life | death (with cause and the beliefs held about the place), near-death, trait shift (`trait-drift`), career change, wealth loss |
| Goals | goal adopted (significant only), goal abandoned, goal achieved |
| Discovery | first discovery of a location (global), personal discovery of a hidden place, boss pattern observed |
| Knowledge | lie told (simulation-only truth), misinformation consequence (bad info preceded harm), guide written, fact sold |
| Social | friendship formed, party formed/left/disbanded (when ≥ 5 hunts together), refused proposal (always when its reasons cite a memory), saved (by whom) |
| Commitments | every break and withdrawal (significance by stakes); created/kept for significant ones (raids, commissions, escorts, debts ≥ 200 col) |
| Economy | upgrade success ≥ +3, upgrade failure ≥ +4, item changed owner (unique items; the value says whether it went to someone, was left lying, was destroyed or went into a home, and the event names whoever it left), weapon taken from the dead, mending (the value says whether by hand or at a shop) |
| Things | `made`: every one-of-a-kind thing made, and a count of food, drink or a remedy only when it is better than a tavern serves or of a rare kind (the value holds the recipe, how far the maker's craft reached and the grade of the main ingredient). A count so told, and a catch that is told, is a *lot*: the world follows it (`World.lots`, and what each pantry holds of it) and records `lot-passed` (to whom, under which agreement), `lot-used` (eaten, drunk or used) and `lot-sold` (to a shop). A plain meal is no event |
| Fights | flight, retreat, surrender, mercy, friendly fire, lasting injury, treated, convalesced, made part fitted or lost |
| Boss | raid formed, attempt (with attendance), retreat, deaths in raid, clear, last-attack bonus |
| World | run ended (reason, day) |

### Significance

`significance = base(kind) + f(magnitude) + rarity bonus (first of its kind in
the run) + participant weight (how many people know the actors) + reversal
bonus`. All weights are in content. A kind's optional magnitude curve handles
signed quantities. Participant weight counts incoming relationships with nonzero
familiarity for each distinct actor at the inspected snapshot; a negative memory
reason marks a reversal. Scores are recomputed for inspection and never affect
decisions. They order biography lines of equally rare kinds, and rank the events `summary` lists and the reportx27s
evidence.

### Kept fights

A world keeps the fights worth keeping, and every attempt on the boss. A kept
fight is the fight's `Setup`, the choices made in it and the digest of its final
state: resolving the setup again under the run's battle pack reproduces the log
and trace, and that is how every reader gets them. What is kept and how many is
in [BATTLE.md](BATTLE.md#kept-fights); the boss attempt is in
[floor1.md §11](floor1.md#11-the-boss). Kept fights carry explicit chronicle
event IDs (not array offsets), and a boss attempt's chronicle events (the
attempt, each surprise, the retreat or clear, the last attack) are among them.

### Separate stream: propagation records

For tracked facts ([knowledge-and-social.md §4](knowledge-and-social.md#propagation-tracking)):
`(time, learner, fact key, value, confidence, source, hops)`, ~36 B each, kept
beside the chronicle.

## 2. Commands

`worldlab --help` lists every command and flag (`-h` also works after a command;
an unknown command or option is an error). Commands:

- Simulate: `run` (prints the final world hash), `world` (run, then write
  `history.html`), `probe` (campaign smoke), `exercise` (campaign counters and
  budgets), `batch`, `play` (the text client, which reads an observation out
  in words or, with `--json`, prints it as the protocol carries it;
  [protocol.md §6](protocol.md#6-the-text-client-worldlab-play)).
- Read a run: `history`, `verify`, `summary`, `stuck`, `weekly`, `bio`, `sample`, `player`,
  `chronicle`, `item`, `fact`, `rel`, `stories`, `why`, `trace`.
- Compare: `compare`, `ablate`, `sweep`, `bench`.

**Run options** (`run`, `world`, `batch`, `ablate`, `sweep`, `play`): `--seed` (default 1),
`--content` (the content tree root), `--battle-content` and `--battle-text` (the
battle rules and narration directories; all three default to `content`),
`--players`, `--floors` (highest built floor to run to; defaults to the highest
floor listed in the pack), `--overlay` (repeatable; [content-cardinal.md
§8](content-cardinal.md#8-overlays-ab-experiments)), `--day-cap` (default 365)
and `-o`/`--output`. `--profile exercise` takes the overlay, floors and day cap
from `experiments/exercise-profile.kdl`. `run` and `play` save a run directory only when given `-o`;
`world`, `batch`, `ablate` and `sweep` require it. The output directory must not exist yet. The
battle pack must cover the world pack, or the command stops.

An observer-pattern overlay uses `pack "story"`; Worldlab sends it to the story
compiler and excludes it from the world pack fingerprint.

`world --progress` prints each completed day to stderr while the simulation runs.
`make run` enables this by default.

`make run`, `make probe` and `make exercise` share the authored exercise profile
in `experiments/exercise-profile.kdl`: three built floors and its stall-rule
overlay, 180 days for a run or exercise, and 60 days for a probe. `probe` and
`exercise` run the profile's three seeds (1, 2 and 42); `exercise` reads its
named counter table and compares its measurements with the budget rows. A row
past its stop line fails the command. The `worldlab probe` and `worldlab exercise`
commands expose the same harness directly.

For the Makefile history run, pass `make run PLAYERS=1000` to override the
population. Without `PLAYERS`, `make run` uses the count in
`content/rules/world/population.kdl` (currently 200).
Pass `FLOORS=1` to stop at the first floor; without it, `make run` uses the
highest floor listed in `content/pack.kdl` (currently 3). For example,
`make run PLAYERS=1000 FLOORS=1` runs 1,000 players to the first-floor clear.

**Arguments.** A player is an id or a unique name. `item` and `why` take numeric
ids. `fact <kind> <a> [--b N]` takes a fact-kind name and its first argument (an
id, or a location name). A time is `dN`, the start of day N, or a number of
minutes. Commands that read a run read it from disk and do not simulate;
`player --at`, `trace` and `why --deep` replay, and refuse a window the
executable cannot reproduce to the stored hash.

`stuck --at DAY` instead takes a numeric saved-day suffix, restores exactly
`snapshots/dNNN.bin`, and never replays: `--at 0` reads the initial state and
`--at 7` reads minute 10,080. The tool prints the actual calendar day, clock
and simulation minute. These boundaries are 18:00, not the calendar midnight
that `d7` means to commands taking a time. New saved native and text-client runs
retain exact daily boundaries; older runs may retain only weekly boundaries.
A missing boundary, a day beyond the
recorded end, or a snapshot with the wrong time, seed, population or input
prefix is an error; another stored moment is never substituted.

### A run directory

`meta.json` (run format 15, seed, content and battle fingerprints, code identity,
players, day cap, end reason, final hash, elapsed time, optional profile, and `floors`: each
floor completed, in the order they fell, with its number, its boss, the minute
and day the boss fell and the hash of the world stored for that minute),
`content.pack`, `battle.pack`, `battle-text.pack`, `codex.pack`, `telling.pack` (the words the
run is told in, bound to `content.pack` by its fingerprint and outside it), `snapshots/` (`d000.bin` and
retained daily `dNNN.bin` boundaries, then `final.bin`, and `floor-NN.bin` for
each completed floor), `inputs.log` (the external players' turns; empty for an all-heuristic
run), `chronicle.bin`, `fights.bin` (kept fights, boss attempts among them),
`propagation.bin`, optional `decisions.bin` (choice scores requested with
`worldlab keep-decisions RUN`; §9), `story.pack` (observer patterns compiled against world schemas),
`story-log.bin` (derived typed matches),
`observations.json` (emergence patterns detected, with evidence) and
`peak-state-bytes.txt` and `weekly.bin` (the compact state and ledger series; §10).
`history` adds `history.html`; `history`, `prose`, `bio` and `sample` take `--telling DIR` and `--story DIR` to tell a saved run in the words and patterns a content tree holds now, without simulating anything. `make run` caches the exact executable once in
`runs/programs/<code digest>` and writes `program.txt` in the run directory with
a relative pointer to it; it keeps no duplicate executable in each run.
Packs and snapshots use postcard behind a format header; `inputs.log` uses
length-prefixed postcard frames. The initial snapshot contains the complete world.
Daily, final and floor checkpoints use an `A2CP` envelope with the chronicle prefix
length and complete-world hash. Loading combines their state with that prefix of
the shared `chronicle.bin`, then validates the hash and invariants. The chronicle
uses the lossless `A2CH` dictionary encoding, including every event and reason.

A floor is completed when the boss the pack names as that floor's is recorded as
cleared. Its snapshot is the world at the end of the minute the boss fell, not
the end of that day. It is written when the run is saved, by replaying from the
last retained boundary before that minute (from `d000.bin` when days were not
stored) with the turns logged up to it, so it is a state the run passed through.
A run saved inside the minute of a clear lists that floor at its next save.
Readers that replay take a floor's snapshot as a stored state like any day's.

`meta.format` is `RUN_FORMAT` (`15`); the other formats are in
[STRUCTURE.md §4](STRUCTURE.md#4-the-contracts). A directory with another
format, or whose packs, final snapshot, hash and input log disagree, is
refused. So is one with a listed floor whose snapshot is missing, is not at the
listed minute and hash, is not the world at that floor's completion or holds
inputs the run does not, and one whose final world has completed a floor that
is not listed. `meta.code` is the digest of the executable that wrote the run; whether
another build may replay the run is decided by reproducing the stored hashes.
The weekly series is required and verified against the final snapshot; missing
or damaged evidence is refused.

### `summary`

The seed, end reason, day and final hash; every metric of the run as JSON (§6),
with the metrics that could not be measured; the top five smiths by upgrades
done and top five brokers by facts and guides sold; the raids and their
sign-ups; recurring parties; and the 15 most significant events.

### `stuck`

`worldlab stuck RUN [--at DAY]` reads the final saved state by default. It picks
the first boss still standing in the front's order, including a field boss that
bars the labyrinth before the floor's boss. With every frontier boss fallen it
says so. It prints the first shortfall and the counts at every stage: living
people, those on the floor, those at the boss's requested level, holders of the
clear-boss goal among them, calls, signers and met attendance on the latest call,
companies mustered, people at the boss place now, attempts and wins. It also
counts the level-ready people without an activity, pending obligation or raid,
those who know a usable subjective route to the boss, and those with injuries
or less than full HP.

These present-state readiness checks are planning guidance. They do not claim
that the signup or muster resolver rejected somebody for being below the
requested level. A goal holder may believe a different boss is the frontier.
The last call shows its window, every signer's retained obligation outcome and
present state, the recorded muster and the company's retained leader, who may
have succeeded an absent caller or replaced a leader later. A future meeting is
shown as not due yet. A no-show receipt alone
does not reveal whether the person was elsewhere, occupied by an activity or
already raiding.

The boss's gate tallies follow, with their evaluated and passed counts and every
recorded refusal reason, accumulated only up to the state being inspected.
Their denominators count evaluations of that particular gate; they are not
unique people and adjacent stages need not share a denominator. A gate never
evaluated says so. Aggregate reasons cannot reconstruct which candidate got
each refusal. `boss-caller-present` observes attendance: an absent caller can
be succeeded by somebody present, and that absence does not veto a muster.
The diagnosis reads saved data and runs the same subjective route
query agents use, without stepping the simulation or regenerating decisions.

### `bio` and `sample`

A biography is what a person's days went on and the noticeable turning points
of the life, with twelve lines as a display ceiling rather than a target; a
sparse life stays sparse.
`BiographyIndex` indexes player events and recognizes story patterns once per
run, then exposes lines with text, time bounds, complete evidence IDs and, for
lines resting on a kept fight, the fight. Templates are authored in
`content/rules/world/biographies*.kdl` (and beside the leisure and fighting
rules); presentation requires them. The rules:

- No single routine event is a line: a hunt, a purchase, a sale, a conversation,
  an equipment attempt, an initial career, level progression, routine goal
  completion. Failed obligations, refusals and minor trait drift need a
  supported consequence or an explicit link to a meaningful loss.
- Routine is told once, as a working life. Each chapter is one line that spans
  the days of it, cites no event and rests on counts: a frame and a row of
  clauses, a clause present only where there is something to count (`text` for
  one of the thing, `many` for more). The chapters are the field (fights won by
  ground and companion, fights run from, spells in bed, ground explored, loot
  sold), the town (conversations by town and partner, knowledge sold and to
  whom, bargains and with whom, guides written), a trade at the water (hours,
  fish, the best of them, what was sold, traded and passed to cooks) or the
  bench (things made and the best grade, who has carried them, orders,
  temperings), their word (promises kept and broken), where they slept and
  with whom, what a free hour went on, and drink and what it cost. Counts come
  from the chronicle and from the tallies each person keeps; nothing is
  re-simulated.
- A chapter has several frames, each true of some working lives only (hunted
  alone, never ran, ran more than won, one ground only, most fights in the
  world, and so on), and every true frame is offered; the row of clauses is
  not part of what kind of line a frame is. One line of the chapter that was
  the person's living is always told, in the rarest frame true of them: a
  trade for whoever took one up and has something to show for it, otherwise
  the field or the town, whichever had more of fights won or conversations.
  The field, the town and a trade are told in one line each at most. A pastime
  that practises the skill of the person's trade is their work: it is left out
  of their free hours, and so is the way of life it earns.
- Deaths, close calls, boss encounters, rescues, hidden discoveries and recorded
  consequences of losses are emphasized. Career or trait changes appear with the
  event their recorded reason references. A refusal after a broken promise keeps
  both events as evidence. Recurring parties, specialist smithing and
  information dealing get authored storylet treatment when the history supports
  them.
- Several events of one kind in one life are one line. A template's `many` is
  its counted form: each token of `text` then stands for everything the single
  lines named, said once each as a row (three by name, then how many more),
  `{count}` is how many there were and `{times}` how often. The line runs from
  the first of them to the last and keeps the evidence of all of them. Rows and
  count words are authored beside the templates (`biography-list-*`,
  `biography-count-N`, `biography-times*`). A kind with no `many` is never
  gathered, and neither is a line that must be told (a death, a floor's fall).
- Which lines a life tells is decided by how common their kind is in this world.
  A line's kind is its sentence with the people and the figures taken out, and
  it is held by every life that could be told it. The rarest kind is told
  first; significance orders only lines equally rare. A kind one life in *k*
  holds is told only among a life's first *k* lines, so what a third of the
  lives have is told in a life with at most two rarer things and what more than
  half have only where nothing else is. A gathered line is as rare as the
  rarest thing in it, or as having that many of the kind where that is rarer:
  one refusal is common and nine are not. Deaths and floor clears are told
  first and regardless.
  Two lines of one theme at most. A way of life earned and later lost is one
  line from the one day to the other.
- A milestone uses its exact date; a date range is for a sustained arc or for
  several events gathered into one line, never a
  run of routine receipts. Lines describe the protagonist implicitly, with
  counterparts kept in roles. A death gets one beat. Surviving a shared clear
  does not imply taking part in defeating the boss.
- Causal language needs an earlier explicit event link or a stable commitment
  reference; a death followed by a career change is not enough. Memory-ring slots
  are not resolved against the final relationship snapshot. A personal retreat
  claim requires the participants to be alive at that event's position in the
  chronicle.

`--why` adds the supporting event IDs. Raw kind labels and belief coordinates
belong to `chronicle` and `why`; what each reason weighed belongs to `why`'s JSON
and `trace`. No line prints a share or a level as a figure: the figures a
biography gives are col, counts and days. Omitting a receipt changes
presentation, not the saved chronicle. Example:

```
Haru (17)
Days 2–6 · Kept returning to the hunt with Mei and Taro.
Day 9 · Refused Ren's proposal, citing an earlier broken promise.
Day 14 · Changed profession to smith after Taro's death.
Day 41 · Died in Boss Room.
```

`sample` prints `--alive` living and `--dead` fallen players (five of each by
default), drawn with a stream seeded from the run's seed, so a run gives the same
sample every time.

### `prose`

`prose <run> [--packet] [--no-render]` measures how the history page's own sentences
read, against the gate of
[STORYTELLING-CAMPAIGN.md](STORYTELLING-CAMPAIGN.md) (I14). It reads the structures the
page is built from (the dated lines of each life as the page tells them, the tie rows a
sheet tells, the chapters) and the chronicle's sentences, and prints each measure with
its gate: lives told, lines carrying a count, the commonest line, outings told twice,
cut-off tie rows, the modal tie words, scales with a crowded rung, grammar defects (each
pattern with a sentence that shows it), sentence shapes, sentences without evidence,
noisy storylets, the chronicle kinds a storylet reads, and the page's size and render
time. It exits non-zero while a gated measure is unmet. `--packet` prints instead the
reading packet: the world's chapters, the page's list of outings, ten lives with their
told ties (five by rank, five by a seeded draw, the same for one run every time) and
every death, as plain text. A grammar defect found by reading is added to the pattern
list in `report/prose.rs` with the sentence that showed it.

`prose` states its gates as numbers (shapes at least 66 per 100 life lines, at least 100 chronicle
kinds read by a storylet). A line a person's own totals tell (`BiographyLine.tally`) and a paragraph
that is a count over the run need no event; every other sentence must carry one.

### `notable`

`notable <run> [--top N] [--explain EVENT]` prints the most notable events of a run with the
parts of each score (rarity, consequence, stakes, novelty, closure), and `--explain` says why
one event scored as it did. The history page's threads, front page, people and gazette, the
Monument and every life's editor read the same reckoning.

`health` also reports, per seed, the share of events with a recorded cause and with a
second link (by kind in `health.json`) and the crowding of the warmth, trust and respect
words.

### The other readers

- `player <run> <player> [--at T]`: the player's full state as JSON, at the end
  or replayed to `T`.
- `chronicle`: one rendered line per event, filtered by `--kind`, `--actor`,
  `--from`, `--to`. A line names the event's reasons (a consideration or trait by
  name, `belief <kind>(a,b)`, `memory of <name>`, `commitment N`, `event N`) and
  never what each weighed. `summary`, `item`, `rel` and the client's `journal`
  render events the same way.
- `stories`: the emergence patterns detected (actors and evidence), then the
  observe-storylet matches (§8); filter by `--storylet` and `--actor`.
- `rel <run> <a> <b>`: each direction's relationship (affinity, trust, respect,
  familiarity, friend, last contact, memory ring) and every event both took part
  in.

Fights have their own bench, `battlelab` (`cargo run -q -p a2-battlelab --
--help`); the commands, suites and tuning loop are in
[BATTLE.md §10](BATTLE.md#10-how-it-is-checked) and
[battle/STATUS.md](battle/STATUS.md).

## 3. `why`

`why <run> <event-id>` walks the event's causal chain (the event, then the
earlier events its reasons reference). For each it prints the rendered line (day,
id, text with its reasons by name, kind), then the reasons as JSON with the weight
of each, and for a belief reason the belief's propagation per actor.

```
d0 #100    Sora Sasaki made an offer at Town of Beginnings (belief location-exists(0,0), belief zone-danger(0,0), timid). [storylet-offer]
```

**`--deep`** also runs the trace of §4 for the event's first actor over the day
before the event.

## 4. `trace`

`trace <run> --player P --from T --to T` replays a window with tracing on and
prints one JSON record per decision the player made in it: `time`, `player`,
`scoring`, the `turn` and the resolver `report`. For a heuristic player `scoring`
holds the candidate careers and methods (goal, utility, whether allowed, every
consideration term with its weight), proposals answered, obligations (keep
against the alternative) and the retention decision (current utility, best
alternative, inertia margin, protection, kept or not). For an external player it
is the logged turn with `controller` `"external"`, the sequence and attempt, and
`scoring` `null`. The window must end within the run, and replaying from the
nearest snapshot must reproduce the stored hash, or the command refuses. This is
the main debugging tool for cognition.

## 5. Provenance and propagation

- `item` prints an item's record (kind, owner, plus, durability, owners in order,
  upgrades, kills, facts, author, last mending, what it was won from) and each
  chronicle event that names it. The history page tells the same as a story (§9).
- `fact` prints every propagation record of one fact (time, learner, value,
  confidence, source, hops), in order: the spread from the first observation,
  each hop's channel, and where wrong values entered and were corrected.

## 6. Batch experiments

`batch` runs N seeds and writes, under its output directory (which must not
exist), one run directory per seed (`s<seed>`) plus `metrics.json` and
`metrics.csv` (per-seed metrics, patterns detected, timing, final hash, invariant
errors), `biographies.txt`, `biography-grades.csv` and `qualitative-review.json`
(the review of §8) and `evaluation.json` (the gates of §8). `--seeds` is a range
`A..B` (inclusive, ascending, at most 10,001) or a comma list, without repeats.
The default is `1..3`, suitable for diagnostic comparisons; one seed is enough to
smoke-test a merge. The current balance campaign and confirmation requirements are
in [TUNING.md](TUNING.md). Three seeds do not establish clearing reliability.

`compare A B` needs two batches with the same seeds. For every metric measurable in
both it prints the median in A and in B, the paired median difference, a 95%
bootstrap interval of it (1,000 resamples, fixed stream) and whether the interval
excludes zero ("exceeds noise"), with the number of pairs. Seeds are paired
(seed k in A against seed k in B), and keyed RNG streams make that meaningful. A
missing metric stays missing, except supported sparse instrumentation counts:
the row must have `funnel.schema_version=1`, `funnel.boss_count` and positive `instrumentation.state_bytes`,
the key must name an actual `Stage` and `Reason`, the stage must have explicit
global attempts and passes, and a boss ID must be within
that row's pack. Such an omitted count is measured zero. An explicitly
unavailable metric, a missing rate or legacy data without metadata remains
unavailable. Rates appear first, followed by final outcomes and other metrics.

### Ablations and scalar sweeps

`ablate --seeds 1,2,42 --day-cap 200 -o experiments/off` runs a whole-pack
baseline and six paired variants. Each disables one subsystem:

| Variant | Exact content transformation |
|---|---|
| `eating` | Remove the fare rules, using the existing no-fare behavior. |
| `leisure` | Reset leisure rules; remove authored pastimes, tastes and lifestyles; remove their enjoyment modifiers from retained traits and conditions. |
| `medicine` | Reset medicine rules to their disabled defaults. |
| `shelf` | Remove remedies and reset apothecary rules. |
| `styles` | Remove fighting-style definitions. |
| `cast` | Disable authored population members, retaining ordinary seeded population generation. |

`--only eating,medicine` selects a diagnostic subset; `--only none` runs one
neutral variant. The neutral variant retains the same pack fingerprint, final
hashes and semantic metrics as the baseline. Timing measurements are excluded
from experiment effects. All variants refresh and validate their runtime data,
check battle mirrors and stop on a run invariant failure.

`sweep NAME=A..B[:STEP] --seeds 1,2,42 --day-cap 200 -o experiments/number`
runs one baseline and each requested scalar point. `NAME` is a generated
selector from the [tuning catalogue](tuning/README.md), or an unambiguous scalar field
name. Array cells require their full selector. Endpoints and steps are signed
integers; the omitted step is `1` ascending or `-1` descending. A step must be
nonzero and point toward the endpoint. The grid includes the endpoint only if
the step lands on it, and permits at most 10,001 points. Sweeping population
count together with `--players` is an error.

Each point freezes the active source tree and overlays, preserving their order,
and compiles the exact scalar change through Cardinal. It uses a validated
overlay when its semantics match the authored replacement, otherwise a frozen
source replacement. Original files and locks are untouched. A masking overlay
is unsupported rather than silently overriding the selected value. Invalid or
unsupported points are recorded individually; setup and IO failures stop the
command.

Both commands use the same deterministic parallel seed runner as `batch`, once
per seed and variant. They preserve `whole/metrics.json`, `metrics.csv` and saved
seed runs, with equivalent directories for each variant. Sweeps also retain
`parameter.json` and frozen point sources under `variants/point-NNNN`.
`experiment.json` format 1 records code and pack fingerprints, seeds, day cap,
population, trial status, differences, intervals and sensitivity estimates.
These diagnostic experiments do not write the full batch evaluation or its
additional replay runs. Only the listed variants are measured.

Effect rows report the paired seed count and deterministic 95% median bootstrap
interval. Funnel rates, including formed raids per actual call, precede final
outcomes. Missing rates stay undefined when their denominator is zero. A pilot
seed estimate scales the observed bootstrap half-width by the square root of
the pair count: its target is ten percentage points for rates, or a relative
tenth of a nonzero final-outcome baseline. It assumes exchangeable seeds and
stable noise and is not a power calculation. Fewer than three pairs, a
zero-width pilot or unavailable baseline is inconclusive; three seeds alone
do not establish that a ten-percent change can be detected.

### Standard metrics

Keys in `metrics.csv` (`summary` prints them all):

| Group | Metrics |
|---|---|
| Outcome | `clear_day` (absent without a clear); `deaths`, `deaths.cause.*`, `.zone.*`, `.day`; `failed_boss_attempts`; `events.<kind>` |
| Combat | `encounters.band.<difference>.group.<size>.*`; `normal_encounter_*`; `victories.starting_level.*`; `encounters.fought/kept/flights/rescues`; `injuries.*` |
| Society | `career.<name>`; `career_changes_per_player_permille`; `town_stayers`; `recurring_parties`; `friendships` |
| Economy | `wealth_gini_permille`; `upgrades_by_players/npcs`; `raider_weapon_plus_p50`; `commitments.pay.*`; `material_price_spread.<item>` |
| Knowledge | `hidden_knowledge_ever_share.HiddenHollow.d<day>`; `propagation_hops_p50`; `misinformation_*`; `events.lie` |
| Commitments | `commitments.<kind>.<state>`; `obligations.*`; `raid_attendance_rate_permille` |
| Cognition | `voluntary_switches_per_player_day_milli`; `completed_intention_duration_*`; `career_aligned_waking_share_permille`; `method_5gram_diversity_permille` |
| Evaluated gates | `funnel.<stage>.attempts`, `.passed`, `.rate_permille`, `.refused.<reason>`; per boss, `funnel.boss<ID>.<stage>.*`; `funnel.boss_count`; `instrumentation.state_bytes` |
| Cost | `elapsed_micros`; `decisions_per_second`; `ns_per_decision`; `beliefs_p50/p99`; `edges_p50/p99`; `chronicle_bytes_per_player_day` (raw); `chronicle_storage_bytes_per_player_day` (encoded); `snapshot_bytes`; `peak_allocation_bound_bytes` |
| Memory of the living | `beliefs.living_p50`, `_p90`, `_p99` and `_max`: beliefs held by those alive at the end; `beliefs.at_limit_permille`: the share of them at their limit; `beliefs.kind.<kind>`: beliefs of a kind held among them all; `beliefs.kind_most.<kind>`: the most of a kind one of them holds, to set against its cap |
| Narration | `narration.kept_fights`, `narration.summaries_citing` |

A metric a run cannot measure (no clear, no raids) is listed under `unavailable`,
not given a zero.

`funnel.*` reads passive gate tallies rather than reconstructing refusals from
the chronicle. Each invocation passes or records one immediate refusal;
`attempts` is the number of evaluations, and `rate_permille` is the passed share
of that same denominator. Repeated candidate queries can count the same person
many times. These rates must not be read as the share of one stage's people who
reached the next. A never-evaluated gate has no measurable rate. Boss rows are
keyed by the boss's dense pack ID, keeping a field boss separate from the boss
whose fall completes its floor. An ID means the boss in that run's pack;
variants must preserve the boss mapping when these keys are paired.
The gate and refusal names are the domain enums in
`crates/sim/src/instrumentation.rs`. `funnel.boss_count` gives the number of valid
dense boss IDs for typed readers of sparse count rows. `funnel.schema_version=1`
identifies the supported stage and refusal catalogue; changing its names or
meaning requires a version bump. An absent count row in
this supported catalogue is zero, while a never-evaluated rate remains
undefined. A batch without this instrumentation metadata does not establish
zero counts. `instrumentation.state_bytes` counts the
tally tables' owned state, shared by the run rather than kept per person.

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

Misinformation metrics count distinct injured player/episode pairs with positive
HP damage. `misinformation_caused_harms` is a conservative lower bound: a recorded
fact used for the selected action was wrong against truth at action start, or a
boss attempt was made on a plan wrong about a phase the fight reached (the cost to
each member is laid to that plan). Holding a wrong belief, a future assumption, a
plan wrong about a phase never reached, or lacking a briefing does not establish
attribution. `misinformation_injured_episodes` counts all injured pairs;
`misinformation_harm_attribution_unknown_episodes` those without an instrumented
decision context; `misinformation_recorded_context_coverage_permille` is
`(injured - unknown) / injured`, when any episode was injured. Diagnostic
wrong-belief-use and unknown-attribution events stay out of journals, outcomes and
biographies; an attributed harm can appear in a biography.

`expedition.*` counts outings beyond a safe place ([architecture.md
§3](architecture.md#expeditions)): `begun`, `ended`, `out`, `kept` and `told`; the
ended ones by `size.{1,2,3-4,5-plus}`, by `depth.{0..7}` (labyrinth levels got down
to) and by `ending.{home,turned-back,fled,wiped-out,boss-fell}`; their `fights`,
`lost`, `col` and `minutes_mean`; `raids` that marched; and `state_bytes_per_player`,
what the run holds of them. `trap.*` is the traps `set`, how often they were `sprung`
(and `sprung.<kind>`), `spotted` and `disarmed`, the `deaths` laid to them, and how
many people hold where one is (`known_by`). `room.*` is the hidden rooms, how many
were `found` and `emptied`; `chance.<kind>` how often each chance event happened. A
death by trap is also `deaths.cause.trap`.

## 7. `bench`

`bench` runs seed 42 at each population in `--players` (default `100,1000`) and
uses `--day-cap` (default `60`). It appends complete metric rows to
`--output` (default `experiments/bench.json`), including code identity, population,
cap, final hash and instrumentation flags. Existing CSV results remain on disk;
new measurements use JSON. The speed gate is < 5 s per 100-player run from an
uninstrumented release build; the 1,000-player row is informational. Performance work is in
[PERF.md](PERF.md).

### Allocation and phase measurements

The default-off `allocation-audit` feature installs a counting `System` allocator
from the isolated, owner-approved `a2-allocation-audit` crate. Normal worldlab
builds do not link that crate. For example:

```sh
cargo run --profile iteration -p a2-worldlab --features allocation-audit -- batch --seeds 1..10 --day-cap 60 -o batches/allocation-probe
cargo run --profile iteration -p a2-worldlab --features allocation-audit -- bench --players 100,1000 --day-cap 60 -o experiments/allocation-bench.json
```

Each seed worker counts its own thread. `allocation.total.requests` counts
allocations plus reallocations during world initialization, simulation and sampled
state accounting. `allocation.total.bytes` counts requested sizes, including the
full new size of each reallocation. Content compilation, snapshot and run I/O,
hashing, analysis and reporting are excluded. Child-thread allocations are excluded;
the simulation inside each seed is serial. These are allocation traffic counts,
not live memory or RSS.

`allocations_per_decision` divides the entire runtime count by decisions.
`direct_allocations_per_decision` and `ns_per_direct_decision` instead measure
native deliberation, ending before turn application. `allocations_per_fight` and
`ns_per_fight` measure actual engine invocations; repeated external-controller
probes count as invocations too. `allocation.{view,review,offers,decision,fight}`
reports invocation counts, gross and exclusive request/byte counters, and timings.
Gross phase costs include nested phases; exclusive costs belong to the innermost
phase. A zero denominator is recorded as unavailable. Timings include the
instrumentation's overhead and cannot establish the release speed gate.

For optional allocation call stacks on Linux, run a dynamically linked,
uninstrumented binary under
[Heaptrack](https://github.com/KDE/heaptrack), an external profiler:

```sh
heaptrack target/release/worldlab bench --players 100 --day-cap 60 -o experiments/heaptrack-bench.json
heaptrack_print HEAPTRACK_FILE
```

Heaptrack requires compatible dynamic allocator interception. The pinned musl
static binaries cannot use this preload recipe; their in-tree counters still work.
Use the trace path printed by Heaptrack for `HEAPTRACK_FILE`. It records process-wide
allocation stacks, including compilation and I/O, so its totals differ from the
scoped runtime counter. Stack capture is deliberately outside the allocator crate.

## 8. Evaluation

The MVP's go/no-go ([README.md](worldlab.md#success-criteria)) is decided from
`evaluation.json` (written by `batch`) and a human review.

### Hard gates

| Gate | Passes when |
|---|---|
| `native_determinism` | running each seed again from scratch ends at the stored final hash |
| `replay` | replaying each run from its initial snapshot with its input log ends at the stored hash; `external_input_runs` counts runs with inputs. External replay is checked by the scripted client ([protocol.md §6](protocol.md#external-replay-check)) and reads `pending-local-scripted-inputs` here |
| `speed` | every run under 5,000,000 µs; `pending-release-build` unless worldlab was built in the `release` profile, and `pending-uninstrumented-build` when an audit feature is enabled |
| `memory` | the sampled peak allocation bound is under 393,216 bytes per player. It counts content and all world state except chronicle backing, sampled at the start, daily and at the end, and can miss an intra-day peak |
| `chronicle` | the largest `chronicle_storage_bytes_per_player_day` is under 2,048, including the codec envelope and every dictionary |
| `invariants` | `validate_invariants` finds no error in any final world |

`cargo run -p a2-worldlab --features memory-audit -- audit-memory runs/my-world`
replays a preserved run with passive allocation instrumentation, requires the
saved final hash, and writes `memory-audit.json` (the same bound as the memory
gate, with no speed claim).

### Emergence

Three patterns are required (`low-risk-town-stayers`,
`broken-commitment-refusal`, `recurring-party`), and the floor must clear through
normal simulation. Each must occur in at least `floor(14 × seeds / 20)` seeds (two
of three, seven of ten); this
is checked only for a batch of at least three seeds in which every run has 100
players and a 365-day cap, and any other batch reports `diagnostic` with the counts.
`specialist-smith`, `information-broker`, `death-caused-career-change` and
`hidden-location-three-hops` are diagnostics and block nothing. The spread of
first-clear days is reported without a minimum (10 days is shown as met or not).

The emergence checklist of [README.md](worldlab.md#success-criteria) is made of
**observe storylets** ([STORYLETS.md](STORYLETS.md)), so it is computed, not
eyeballed, and the same patterns become story beats in biographies.

### Biography review

`batch` writes `biographies.txt` for the first ten seeds (five living and five
fallen players each, drawn from a stream seeded by the seed, with evidence IDs) and
`biography-grades.csv` with an empty row per player. Grade each of the 100
biographies 0–2 on:

| Criterion | Question |
|---|---|
| Distinct | Could this be swapped with another sampled life without anyone noticing? |
| Coherent | Do the chapters follow from each other? |
| Relational | Did specific other people change this life? |
| Epistemic | Did what this person knew (or wrongly believed) change it? |
| Material | Did money, items or skills shape it? |
| Persistent | Are there multi-day pursuits, not just reactions? |

Pass: median total ≥ 8/12, and < 10% of biographies score ≤ 4.
`qualitative-review.json` and `evaluation.json` carry the status
`pending-human-grades`; the review stays a required gate until a reader grades.

### Model trials

Model-driven life trials and a blind lineup (LLM-played lives mixed with
simulated ones) are optional research and not built; `evaluation.json` lists the
blind lineup as `not-required-for-mvp`. External-controller verification uses scripted inputs
and input-log replay to the same hash.

### The verdict

`go_no_go` is `no-go-automated-gates-failed` when determinism, replay, the
chronicle gate, the memory gate or the invariants fail, when a release build is
too slow, or when the emergence gate applies and fails; otherwise
`pending-hard-and-human-gates`. The automated gates never say go on their own.

### Success criteria

A run is judged by `worldlab batch` over three seeds, which writes
`evaluation.json` (hard gates, emergence, the qualitative review's status and the
go/no-go) beside the batch's `metrics.json` and `metrics.csv`. The decision is
recorded in [DECISIONS.md](DECISIONS.md). [worldlab.md](worldlab.md#8-evaluation)
describes the evaluation.

#### Hard gates (must pass)

| Gate | Threshold | How it is evaluated |
|---|---|---|
| Determinism | Same seed gives an identical world hash from two separate native runs | `cargo xtask determinism` runs each determinism seed twice in separate processes. The batch evaluation also re-simulates every run in-process and compares the hash |
| Replay | A run with an external player replays from its input log to the same hash | The evaluation replays every saved run from its snapshots and input log to its saved hash, and reports `external_replay` as pending until a scripted external run (`experiments/external_replay.py`) is verified |
| Speed | 100-player run to first clear (or 365 days) in **< 5 s** | Elapsed time of each run; the gate reads `pending-release-build` unless worldlab is a release build |
| Memory | Peak simulation state **< 384 KB per player** (excluding chronicle) | The sampled allocation bound ([architecture.md](architecture.md#11-memory-budget-per-player)); `audit-memory` gives the instrumented peak |
| Chronicle | **< 2 KB per player per sim-day** average | `chronicle_storage_bytes_per_player_day`, from the actual lossless encoded history; raw postcard size remains a diagnostic |
| Invariants | Property tests pass; no run's final world fails validation: col conserved except at documented sources and sinks, every item has exactly one owner or location, no player in two places, every commitment ends in exactly one terminal state | `cargo test`, and `validate_invariants` on every run |

#### Required emergence (across three seeds; each item in at least 2 of them, none hardcoded)

- A town-stayer group (alive after day 3 and never past the West Field, the first
  field) of at least 5 players, whose mean boldness is below the population's.
- A broken commitment followed by the wronged player later refusing a proposal from
  the breaker, with the broken commitment in the refusal's causal chain.
- A recurring party (the same 3 members, at least 5 hunts together).

The floor must clear through normal simulation in at least 7 of the 10 seeds by the
365-day cap. The 30 to 60 day range remains a balance target.

The patterns are detected by `a2_analysis::stories` from recorded events and their
causal references. The evaluation computes the required occurrences as
`floor(14 * seeds / 20)` (2 for three seeds, 7 for ten) and reports pass or fail when the batch has
at least three seeds of 100 players with a 365-day cap; any smaller batch reports
`diagnostic`.

#### Emergence diagnostics (reported, without required occurrence rates)

These systems and their evidence detectors are kept, and counted in every batch:

- A smith who upgrades at least five other players' weapons.
- An information or guide seller with at least five distinct customers.
- A career change caused by a witnessed death (reason codes show it).
- Hidden-location knowledge spreading through three hops.

First-clear day variation is also reported (the range, with a 10 day target)
without a minimum spread. These diagnostics do not block acceptance; the hard and
qualitative gates still apply.

#### Qualitative gate

For three seeds, sample 5 survivors and 5 dead per seed (30 biographies), read them,
and grade each from 0 to 2 on: distinct, coherent, shaped by relationships, shaped
by knowledge, shaped by material conditions, persistent across time. Pass: median
total at least 8 of 12, and fewer than 10% of biographies scoring 4 or less.
`worldlab batch` extracts the sample and writes `biography-grades.csv` and
`qualitative-review.json`; the status stays pending until a reader grades. Failing
this gate sends the next work to cognition, not to more content.

Paid LLM play trials and a blind lineup mixing LLM-played lives with simulated lives
are optional experiments, not verification requirements.

## 9. One-run world history

`make run SEED=1` builds and caches the iteration-profile worldlab executable,
runs one simulation with the exercise profile through its ending or the 180-day limit, writes a fresh
`runs/run.*/` directory with the run (§2) and `history.html`, and prints the path.
Open the HTML directly in a browser: its styles are embedded and it needs no
server, network or paid model call. The iteration profile keeps this loop quick; it
does not certify the release performance gate.

The equivalent is `worldlab world --profile exercise --seed 1 -o runs/my-world` (which runs, saves, then
renders) or `worldlab history runs/my-world` on a saved run. `history` only reads;
it does not simulate or replay, and works with any build whose pack and snapshot
formats are compatible.

The page's stylesheet (`style.css`), scripts and templates (`templates/*.html`)
live in `crates/worldlab/src/report/` and are compiled into the executable.
`worldlab history RUN --assets crates/worldlab/src/report` reads the same files from
that directory instead, so a change to any of them is seen by rendering again, with
no rebuild. The directory must hold the whole set; a missing file is an error and is
never made up from the compiled-in copy. `make` (the default target, `make history`)
does this for the newest `runs/run.*`, or `RUN=dir`, using the already built
`target/iteration/worldlab`; it never invokes cargo, which would rebuild on an edit.
The first render of a run decodes each kept day's state to reduce it to an economy; those
reductions are written to `economy-days.bin` in the run directory, so later renders read
them instead. The file opens with the digest of the executable that wrote it and is ignored
(and rewritten) by any other build, since a reduction is that build's code. It is derived and
safe to delete; a file that cannot be decoded stops the render and is named.

The templates are Jinja, rendered by `minijinja` 3 (a dependency of `a2-worldlab` and `a2-battle-text`). A value a `context!` takes is moved into it, so a borrowed string is cloned or dereferenced, and a serde type is wrapped as `Value::from(minijinja::value::Serde(&x))`.
A renderer gathers what a panel or sheet says as values and names the template that
lays it out: `self.assets.render("economy.html", context! {…})`. Three rules hold for
every template:

- Lines are trimmed and joined with nothing between them, so markup is indented as
  reads well and the page carries no stray space. Words that need a space between them
  stay on one line.
- What a renderer passes with `assets::html` is markup and is written as it is (a
  mention, a sentence with links in it, a drawing). Anything else is text and is
  escaped where it is written, by the report's own `escape`.
- A name a template uses and was not given stops the render, as does a template that
  does not exist. `Assets::built_in` and a directory must list the same files; a test
  compares them.

`templates/ui.html` holds the parts shared between templates as macros (`facts`,
`story`, `gearlist`, `worklist`, `rank`, `karma_bar`, `valence`); a template takes the
ones it uses with `{% from "ui.html" import … %}`.

Every panel, sheet and drawing is laid out by a template: a renderer computes what it
says (figures, sentences, the coordinates of a drawing's marks) and a template writes
the elements. `templates/blocks.html` lays out a sheet that is a plain run of parts
(an opening line, grids of facts, headed timelines); a sheet with a layout of its own
has a template of its own. What Rust still writes as markup is deliberate and small:

- the mention link itself (`Ctx::link_marked`) and the library's `<template>` wrapper,
  which are written hundreds of thousands of times a page and are kept off the
  template engine for that reason;
- the shared-fragment bank and the icon symbols (`fragments.rs`, `icons.rs`), which are
  page machinery and not design;
- a few inline tags inside composed sentences (a `<span class="meta">` aside, a line
  break in a list of lines), which travel with the sentence;
- a fight's blow-by-blow telling, which `a2-battle-text` writes beside the narration
  it lays out.

The report panels are registered in `report/panels.rs`: each entry names its
title, anchor, place around the chapters, visibility rule and renderer. The same
order drives the guide and story. Person and fight sections have their own
ordered registries in `report/person.rs` and `report/fight.rs`, with section
renderers in separate files. A new panel or section needs its renderer and one
registry entry. A person's section also names its column: who they are in a line runs across
the top of the sheet; the wide column tells the life (lifeline, story, works, ties,
knowledge, journal); and how the person stands (the figures a reader looks for first,
what they carry, who they are, standing, livelihood, company, things) runs down the
narrow one beside it.

**The head of how a person stands** is who they are in a line, then the figures a
reader looks for first: server rank, total XP, wallet, where they are, the level of
their fame, their hidden karma as a bar, and the band they are in with a link beside it
to every band they have been of (`Ref::Bands`, key `nP`: each band and their part in
it). **Standing** opens on health, fatigue and stress, each a bar beside the word for
it (stress on the track nerve is read on), then how many people they know. A bar
carries no figure beside it: pointing at it, or focusing it, says the figures behind it
(health as points of strength, fatigue as a share of a thousand, stress of a hundred
with its nerve level, karma against its limit) in a tooltip, by `data-reveal`. There is
no separate nerve, renown or bands section.

**The lifeline** is one life on the scale of the run: level and purse as two lines, a
bar for each state held (nerve broken last), and under them the courses of stress, karma
and fame. Each course is a line with a dot at the five changes that moved it most; a
dot says what it was (the day, the cause, the change and where it left them) when it is
pointed at or focused. Stress is read from the nerve changes in the chronicle. Karma is
replayed from the chronicle's karma judgments with the world's daily settling toward
zero, and ends where the world has it. Fame comes from the simulation's authoritative
recorded daily tally of living holders' beliefs. Every calendar day is retained,
including days with no completed activity; previous days freeze at their closing
midnight, and the final sample records the current minute. Forgetting, confidence
decay and holder deaths therefore appear in the line. A subject's fame continues after
their death, and its endpoint, sheet figure and ranking all use the same recorded
value. Dots mark the five largest positive day-over-day rises, with equal rises in
ascending day order. Propagation receipts do not supply fame values. Older saved runs
without this series are rejected by snapshot format 45 and run format 14; the reader
never fabricates missing history. A course with nothing to show is not drawn.

**A way of life someone came by** (a name earned by how they spent their leisure,
what a nerve test left, what a widening journal made of them) is a link, under
Character, to their own history with it (`person/way.rs`, key `aPxT` for player P
and trait T): what it is, the grade they hold it at, what each nerve test that left
it came of and how deep it went, and every chronicle line that gave it, deepened it
or took it away, in order, each with its why. What they came with from the first
day opens the codex's account of the trait as before.

**What a person carries** is its own section above Character (`person/kit.rs`,
`templates/kit.html`): a few short lines, each a label and then the things themselves as
a picture beside a name and a note of what there is of it: the weapon in hand, armor, any
made part, the belt and the pack. A belt or a pack with nothing in it is not drawn, and
someone carrying nothing has no section.

**Expeditions** are told in the life story, among its other lines and in the order they
began: the days it lasted, the chip that opens it, how far it got and how many fights it had.

Switching floors changes the page where it stands: the reader is left at the same
scroll position in the other floor's history.

The panel refactor alone preserves the seed 1, 60-day history byte for byte.
A separate narration correction changes summary wording: followups of one causal
beat share a grammatical sentence, and an account of carried wounds cites that
history without adding a duplicate recall. The original eight-day corpus
(seeds 1 and 2, 31 kept fights) covered 878‰ of weighty events before this fix;
a diagnostic over consecutive seeds 1 through 12 (242 kept fights) covered 893‰.
The original two-seed test now passes its unchanged 900‰ coverage gate and
sentence limits. The wider diagnostic did not replace the bounded test corpus.

Repeated mentions share one entry in the page's library, so each player
biography is generated once per tab. A sticky sidebar opens search, names the
floor in view (a menu when there are several), and links every history
chapter. Its Floor guide card opens the page's largest dialog, a four-column directory: Players,
Bestiary, Places and Floor bosses. Each column scrolls under its own heading while
the dialog holds still. The player column lists everyone and sorts
by fighting, every recorded field and the three nerve measures; a row is the place,
the name over the figure the place is by, and a rank
course across the floor snapshots (the life's levels when there is one snapshot). Equal ranks go to the
lower player id. The other columns group creatures, places and bosses by
reached floor, with what belongs to no floor last; creatures show their level, bosses say whether they have fallen,
and a place's sheet names its floor. A story section is headed by its title alone. The story starts with the run's
timeline, the economy and the floors as maps (all below), then its chapters,
the notable groups, the world's knowledge, the notable works and the things
with a history; it does not repeat the leaderboard. The page keeps its desktop layout at every width. Wallet-loss events remain in the chronicle and can still
affect drift, but they are omitted from life-story beats and their causal prose.
The seed is in the page title and nowhere else. A sheet shows only what says
something new: a kind line is not repeated as a fact, a fact the heading or table
already gives is left out, and what is empty is not mentioned.

Every entity in the prose (player, place, boss, creature, item, recorded fight) is a
link, battle logs included, and so is every term of the game: a status, wound, body
part, gauge, stat, damage channel, weapon family, technique and its tells, a piece
of equipment as a fight knows it, a kind of combatant, a doctrine, a skill, a kind
of fact, a career, a boss pattern, a condition, a habit, a scale, and the report's
own words (level, col, karma, last blow, damage dealt). An entity link is underlined in its kind's colour; a term has
a dotted rule and a quiet tint by its family.

Hovering briefly or focusing any of them shows a small tooltip: what kind of thing
it is, its name, and what its sheet opens with, links and all. A mention that stands
for someone's figure carries a line of its own, shown under the name: the figure
behind the word. A hover waits 120 ms before showing its tooltip, so a quick pass
does not open one. A mention inside a tooltip opens a tooltip of its own on top of it, and the chain
stays open while the pointer is in any of it. Leaving a mention closes
its tooltip, and those opened from it, immediately; a clear strip bridges the small gap to the tooltip so it
remains reachable. Moving to another mention closes the old tooltip before the new
hover delay. Karma's tooltip also lists the maximum lean for each eligible draw.
Terms inside a tooltip can be clicked. Tooltips work inside open sheets
as in the story and are announced through `aria-describedby`; Escape closes a
tooltip before a dialog.
Weapon and armor tooltips include current durability, combat values, upgrade limits,
weapon type where applicable, and vendor prices.
Touch has no hover, so a tap goes straight to the sheet. Clicking opens the full
sheet as a floating dialog. Dialogs stack: a link inside a sheet opens another on
top, a step down and to the right, leaving the one beneath as it was. Escape, the
close button and a click on the dimmed surround each dismiss the topmost only, and
focus returns to the link that opened it. A link to something already open returns
to it. While a dialog is open the page behind is inert and does not scroll. The
address names the topmost dialog, so `history.html#p0` (player 0) or `#e12` (kept
fight 12) opens that sheet directly; the other keys are `l` (place), `b` (boss),
`m` (creature), `k` (kind of item), `g` (a piece of gear), `s` (a followed count of
food, drink, remedies or fish), `w` (a notable work, by the chronicle event it is
told at), `c` (a hunting company), `h` (a household), `r` (a raid's company), `y` (the why of a
chronicle event), `d` (a death, by the player), `f` (a fact of note) and `a` (one person's history with a way of life). An address may
name a tab before the key (see below); without one it means the last tab.

Each entry is rendered once into an inert `<template>` library with its tooltip text,
however often it is mentioned, and a mention carries only its key, so file size grows
with entities and terms rather than with mentions. The term library contains
only terms reachable from the rendered history, entity sheets and their nested
explanations; it does not eagerly render the entire content vocabulary.

### Notable events and notable works

After its chapters a tab lists the notable things of its stretch in two sections, chosen
alike: **Notable works** under `#works` holds only what was made (a first of a recipe,
the finest work of a craft yet, a masterwork, a piece made to order or a prosthetic; the
kinds in `a2_analysis::works`'s tangible list), and **Notable events** under `#events`
holds the rest. Person sheets and the timeline carry the same two lists. What
was caught, made, found, kept and lost that few in the world did, beside the kept
fights and chosen the same way, by a threshold and not by hand. `a2_analysis::works`
reads them from the chronicle and resolves nothing again. Each kind of event the
trades record (a catch, a first of a recipe, the finest work of a craft yet, a key, a
chest, a book, a home taken or lost, an inheritance, a nerve broken) belongs to one of
eight fields: water, table, bench, keys and chests, books, home, counter, nerve.

- **Rarity.** An event keeps its kind's authored significance times
  `(limit + 1) / (limit + times)`, where `times` is how often the same thing happened
  in this world (the same fish, key, recipe tier, name or place where the kind is about
  one, else the kind) and `limit` is one for every ten people. Kept below half its
  weight it is not told, so what happens to more than about one person in ten is left
  to the tallies.
- **Firsts and largests.** Where being first is the point (a first catch of a fish, a
  hidden water found, a first of a key) only the first is told, and with it any done
  to someone's order. Of a common kind with
  a price (a sale or purchase at a shop, a fact sold, a trade between two people by
  the col in the terms they agreed) only the largest is told, against the middle one.
- **Consequence.** The rest of a work's story counts for it: events of the same order,
  the same thing, the same tenant in the same place, the same person's nerve, the same
  death mourned. Each adds a quarter of its own weight, to at most the work's weight.
  A thing a step rarer than common adds a quarter of the weight for each step. An
  event that is part of a weightier work's story is told there and not again.
- **History.** A work about a thing also counts what happened to the thing afterwards
  (below), to at most the work's weight again: a blade that passed through four hands
  and was at a boss's fall is told where one that sat in its maker's pack is not.

A tab shows the best three of each field, no more than two of one kind, each a dated
line of the chronicle with a chip: a sword for a fight, a star for a notable work.
The chip opens a sheet: the line with its links,
who, where, when and how rare (`the first of 3 in this world`), then the rule the
thing came by and the figures in it from the packs and from what the world kept (a
catch line's share of its water's table and the proficiency it asks, a fight for a
named fish round by round, a recipe's difficulty and what a grade costs, what a chest
held, a book's lessons, a home's rent and who lives there, the stress a nerve broke at
and what was done before it mended), the terms two people agreed and how they stand,
and the rest of the story as dated lines. Whatever is read of a person is said as of
the tab's moment. A work chip also follows any life-story line or chapter paragraph
whose evidence is the work, and a person's sheet lists the works they are first in.

### The kitchen and the line

A run that kept cooking or fishing contests (`world.work.records`) has a panel for
them after the notable works, under `#work-bouts`. It is a glance, not a log. A
tally gives the kept bouts by grade, 1 to 5, as small squares coloured from red
through amber and grey to green with the grade as a digit (so colour is never the
only word for it), and how many bouts had something slip. Below it, a Kitchen strip
and a Line strip hold one row per dish or fish, best work first, up to six rows a
side (the rest are counted, "+2 more dishes, 5 bouts"). A row is a mark for each kept bout in
order: a dot on the corner means a sign was missed and left a mishap, and a ring marks the
best grade of that side. Each mark names its day, person, grade, signs read, mishaps and
product when pointed at, and opens the person's sheet. The dish or fish is a mention of the
thing. Under each strip are at most three best bouts (grade 3 or better, starred, green) and
two worst (grade 2 or worse, crossed, red), each with its signs read and mishaps. The engine's
own events are replayed only to count signs answered and read the mishaps; no per-tick
telling is shown.

### Notable expeditions

Every time a person or a group leaves a safe place is one expedition
([architecture.md §3](architecture.md#expeditions)). After the notable works a tab
lists the notable expeditions of its stretch, under `#expeditions`
(`crates/worldlab/src/report/expedition.rs`; what is listed is
`a2_analysis::expeditions::notable`). The list is for what stands out, so each heading
has a bar and shows at most three outings (`PER_NOTE`):

- **Raids on a boss**: a march that brought down its boss, lost someone, or went in
  force (three people or more, `RAID_COMPANY`). A raid call is often signed and walked
  by one person who comes home having fought nothing; that is not listed. A boss's fall
  ranks first, then the dead, then the company's size and fights.
- **The furthest down** and **The richest**: records. An outing is in the running only
  if it went deeper (higher floor, then level), or took more col, than every outing the
  history holds that set out before it, so these name who first got somewhere, not
  everyone who got there again.
- **The deadliest**: outings that lost two people or more. One death is the ordinary
  price of going out alone and is on that person's own story.
- **What was found**: outings that found three hidden things or more (`FINDS_LEAST`);
  a chest does not count.

Traps met is no longer a heading: a trap count is incidental to an outing, and many outings tie at
four or five. A heading with nothing that
clears its bar is not shown, and a stretch with none has no list. An outing is
listed in the tab of the stretch it set out in. Each line says who went, from where,
how far, how many fights and how it ended, and ends in a chip that opens its sheet.

**An expedition's sheet** is built like a fight's: what it came to, then what happened.

- **The summary.** A badge for how it ended (came home, turned back and why, driven
  off, none came back, a boss brought down), who set out from where and how far they
  got; when, for how long, led by whom, how many went, how many came back and who was
  lost; its fights by outcome with how many of them the run kept; what it cost in hit
  points, remedies and lasting wounds; what it took in experience and col, in all and a
  head; what it found. The fights by outcome are the tally's, and the test
  `every_told_outing_of_a_real_run_has_a_sheet_whose_summary_agrees_with_its_log` holds
  the log to them.
- **A raid** has more around it, on the same sheet: the call (who sounded it, where,
  for when), everyone who put their name to it with what became of the promise, the
  muster, who left before it was over, the plan it agreed phase by phase with how sure
  it was and whether each was right, the other times it set out, and what the boss's
  fall paid each of them, from the kept fight's receipt. Its battle list shows every
  fight the outing logs or retained fight records identify, in time order, with the
  enemy, place, outcome and recorded costs and rewards; a retained fight opens its
  full battle sheet. If saved tallies count fights whose individual log lines were
  not kept, the sheet says how many cannot be detailed.
- **The route.** The outing as the ground it crossed (`templates/route.html`): safe
  ground at the top, the field under it, then each level of the labyrinth it stood on,
  tinted as the floor's map tints them. A stop is drawn for each place in the order it
  was walked, so the path steps down into the labyrinth and back up, and what happened
  is strung along it at the place it happened: a fight as a dot tinted by how it came
  out, a find or an opened chest as a diamond, a trap as a triangle (hollow when
  spotted or made safe), a death as a square, a boss's fall as a ring, anything else as
  a small dot. A place, a kept fight and a death open their sheets; every mark names
  itself under the pointer. A place's sheet draws the same ground with everyone's routes
  worn into it (see *Where it happened*). A place is named under its first stop. A long outing keeps
  its scale and scrolls sideways.
- **Who went**, each with what became of them.
- **The log**, behind a disclosure. Every line dated to the minute, in the order things happened: each place
  come to (and by whom, once a group has parted), each fight with what was met, how it
  ended and what it cost and gave, and whatever else the log holds, told in the
  chronicle's words with its people, places and things as links. A fight the run kept
  ends in its chip, which opens the battle sheet; that sheet's summary says "Fought on"
  and links back.
- **Afterwards.** What happened to its people within a day of its end: who died, who
  left a party or a raid, whose nerve broke.

A trap named in a line opens its kind in the codex: what notices it, what makes it safe
and what it does, each with its number, where it is set and how often it has been
sprung, spotted and made safe.

An outing whose log the run kept is told from the log. One whose log was not kept (it
weighed too little against the others) is told from the chronicle events that name it,
and says so: its arrivals and whatever else a log would hold are there, and its fights
are in its tally only. An outing that weighed nothing is counted and has no sheet. A
chip for an expedition follows any life-story line or chapter paragraph whose evidence
happened on a raid or on an outing whose log was kept.

### The story of a thing

A thing of note tells its own story on its sheet, which opens wherever its name is
clicked (a fight's rewards and telling, a person's equipment and work block, a work's
sheet, the player directory, a life story). A thing is of note when it was made, has been tempered,
is rare or better, is a boss's prize, is a book or something written, or has changed
hands; a plain shop thing nobody did anything with keeps the short sheet. The sheet opens
on the story in one line, which is also what closes its tooltip, then gives the facts
every piece has and the story as dated lines, each person, place, fight and thing in
them a link:

- **How it came**: made (by whom, where and at what station, how good, how far the
  maker's craft reached against what the recipe asks and what that makes it, what the
  station or the main ingredient did to that, what went in, where a key it asks for
  comes from and when its maker last took one, whose order it was and on what terms,
  whether it was the first of its recipe or the finest of its craft yet), bought, carried
  in on the first day, fallen in a fight (from what, who did most to win it, the kept
  fight if it was kept), the prize of a last blow, a quest's reward, found in a chest or
  come upon, written.
- **Every change of hands and how**: sold for how much, traded for what, given, lent and
  given back, handed over to be worked on and back with the work done (each by the terms
  of the agreement between the two that names the thing), taken up when its owner died,
  bought from an estate, picked up from where it had lain and since when, left lying,
  stood in a home, taken apart, sold to a shop.
- **Each tempering** (who did the work, for whom, whether it took) and **each mending**
  (by hand or at a shop; a run of them is one line).
- **The kept fights it was carried into**: who carried it, against what, how it went,
  how many fell to its bearer, with the fight's chip.
- **Where it is** at the tab's moment and with whom, or how it was lost.

`a2_analysis::things` builds the story from the thing itself, the chronicle events that
name it, the agreements that name it and the kept fights whose setups carry it; the one
thing resolved again is a kept fight, for its bearer's kills. `report/things.rs` words
it. A tab's sheet is built from that tab's world, so it tells the story as far as that
floor's fall.

Food, drink, remedies and fish are counted, not singled out, so theirs is the story of
a **lot**: one making, or one catch. Its sheet (`s` and the lot's number) says who made
it and from what, at what grade and why, whose catch its main ingredient was when that
was followed, who it was sold or given to and for how much, who ate, drank or used how
many and what it did (a taste of home, a meal to remember, a life a remedy kept), what
went to a shop, who came back for more, and what is left and with whom. What the record
does not follow (a home's store, a hook, an errand) it says it does not. Within one
pantry what is of no lot is used first, and then the oldest lot.

A person's sheet has a block of the things of note they made, the lots they cooked,
brewed, mixed or landed, the things of note they carried, and the lots they hold. A
kind's sheet names the lots of that kind. After the notable works a tab lists its
**notable things** (`#things`): the things and lots of the stretch whose story weighs
at least `WORTH_LISTING` (800: two changes of hands and a boss's fall, or four changes of
hands), ranked by how much (hands, kept fights, a boss's fall, temperings, people
who had some), the first five each under its own name with its story in a line, and the
count of the rest. Almost every made or bought thing is handed on or tempered once, so
a lower bar listed the run's ordinary traffic (92 things with a history in a 60-day
run, seven of them at or above the bar); the rest stay on the sheets of whoever made or
carried them.

### A tab per floor

The page has one tab for each floor the run completed, holding the history as it
stood at the minute that floor's boss fell (the floor's snapshot, §2): the
standings, every sheet with the life story as far as it had gone, the fights kept
by then, and the people, creatures, places and bosses reached by then in the Floor
guide's four columns. A run
that stopped on a floor it had not completed (everyone dead, stalled, the day
cap, still running) ends on that floor's tab, labelled unfinished and standing at
the end of the run. A run that ended at its last floor's fall has no tab after
that floor's. The last tab is the one shown first, and a run on one floor has one
tab.

A tab's chapters tell its floor: what was recorded after the floor below fell
(from the start, for the first) up to its own moment. What a chapter says of how
things stand (who lives, careers, the largest purse) is the tab's moment's, and
a pattern is told in the tab whose stretch holds some of its evidence. The
ending chapter says how that floor ended. What a codex entry counts across
players it counts at the tab's moment, and says so ("when floor 1 fell").

The tab bar is at the top of the world guide and stays there as the guide
scrolls. A tab is a link: `history.html#floor-1` shows that tab, `#floor-1/p0`
opens player 0's sheet as that tab has it, and `#floor-1/chapter-2` goes to its
third chapter. A name with no tab before it (`#p0`, `#chapter-2`) means the last
tab, and the last tab's own addresses are written that way. Choosing a tab is a
step in the browser's history, so Back returns to the tab before; opening and
closing sheets rewrites the address in place, tab included. Sheets, tooltips and
the guide work inside the shown tab, and a mention opens that tab's entry and no
other's. Without the script every tab is shown, one after another.

Each tab's entries are rendered from its own world. An entry that comes out
byte-identical in several tabs (a term of the rules, a creature, an item or a
kept fight that has not changed) is stored once and serves them all; where tabs
differ, each distinct entry is stored once and names the tabs it serves in
`data-floors`. Where a player stands differs from tab to tab, so in a page of
several tabs a player mention inside an entry does not carry it: the script
gives it the standing of the shown tab's directory. A page of one tab is
written as it always was.

### Economy

Before the chapters, each tab has a small section of the world's economy as it
stood at the tab's moment (`a2_analysis::economy`, `report/economy.rs`). It
opens on one sentence: the col the world began with, what came in, what went
out, and what the living hold. Then it shows change over the run's days:

- **Col in circulation by day**: one line: what purses and estates held, which is all
  that came in less all that went out for good. A point stands at the first minute, at
  the start of each day the run kept a snapshot of (`snapshots/dNNN.bin`, read with
  `storage::saved_day`), and at the tab's moment, so every point is the world's own
  ledger and none is reckoned between. The line's title gives its figure at every
  point. A run that kept only some days says how many and joins those. Reading a day
  restores and validates that day's world, which is most of what the page costs to
  render.
- **Where the col came from and went**: one flow drawing. At the left, what the purses
  began with and each way more came in; at the right, each way it went out for good
  and what is still held; a trunk between them the height of the whole. A band is as
  thick as its col and titled with its figure and share. Ways out wear their category
  colours, ways in the page's good, and what was and is held the text's ink.
- **Made, Caught, Eaten and drunk, Sold**: a row for each sort: its name, a small
  line of what each kept day added to it, and the count it came to. Made, caught
  and eaten are counted by rarity, and each row wears its rarity's colour; only the
  rarities something reached have a row. The line's title says every day's figure.
  Made is the units of each kind of item that entered the world made, by the
  rarity of the kind (parts and stock are not kinds of item and are not counted);
  Caught is fish by rarity from the waters' tallies; Eaten and drunk is the units
  of each kind taken as food or drink, by rarity; Sold lists only what happened:
  the catch sold to shops and, between people, the goods of kept sales by kind.
  A row of rare or better kinds is a link: it opens the things of that rarity the world
  followed, heaviest story first, each linking to its own sheet. Only kinds that are rare or
  better are followed (`ItemRarity::is_followed`): their unique pieces, and the counts of food,
  drink and fish whose making or catch is told. A plainer kind is only counted.
- **Town prices for stock**: a row for each stock and a column for each town
  with a market, each cell a line through the weekly prices
  (`World::stock_prices_by_week`) ending on this week's figure. A row shares
  one scale, so towns can be compared within a stock.

It is plain HTML, CSS and inline SVG with no script: every figure is in the
text, a flow band carries a `title`, and a price line an `aria-label`
with every week's price. The bar colours are roles of the stylesheet
(`--series-1` to `--series-5`), stepped separately for light and dark. A world
in which nothing was made, sold, earned or spent has no section. A later tab tells
the run from its first day to that tab's moment; there is no second telling of
"the whole run", since the days are drawn. Its address
is `#economy` (`#floor-1/economy` in an earlier tab).

### Time made visible

Each tab's masthead ends on the run's timeline (`#timeline`, `#floor-1/timeline` in
an earlier tab; `a2_analysis::timeline`, `report/timeline.rs`): rows of small
inline drawings on one scale, from the first minute to the tab's moment, so a tab
draws its own days and nothing later. The lanes:

- **Floors**: a bar for each floor opened so far, from the day its way opened to
  the day its boss fell (open-ended and dashed while it stands), labelled with
  both days; a ring where someone first stood on it, a triangle for each field
  boss fallen, and a dot at the fall that opens the kept fight that won it (the
  boss's sheet where no fight of it was kept).
- **Alive**: one line that steps down at each death, with the count at each end.
- **Deaths**: one square a death, stacked by the day it fell on, each opening the
  one who died.
- **Raids**: a tick for every call, a ring for every muster, and a diamond each
  time a company went through the door, which opens that fight. The lane is left
  out of a history nobody called a raid in.
- **Kept fights** and **Notable works**: a dot for every fight the world kept,
  tinted by how it came out, and a diamond for each of the best three works of
  each field so far; each opens its sheet.
- **Day**: the axis, with the tab's last day always said.

A faint dotted line runs down every lane at each floor's fall. A mark that stands
for something with a sheet is a link like any mention (the page's tooltip names
it, a click opens it, in the tab it is drawn in); a lane with nothing to open
carries its figures as its title. Marking every kept fight makes every kept fight
reachable, so a page holds a sheet for each.

A person's sheet has the same for one life, above the life story: **Where** (a
band for each half day, tinted by the kind of ground of the place most of it was
spent in, each place's bands opening the place and saying how long was spent there
over how many stays), **Level** and **Purse** (one stepped line each on its own
scale, with where it began and stands), a thin bar for each state held (housed,
wounded, infected, nerve broken, drunk) with its days, and **Story**: a row for
each line of the life story in the story's order, a marker where it begins and a
rule through the days it spans. A marker and its line carry the same number:
pointing at either lights both, and a click on a row brings its line into view.
A life that ended stops at a red tick and the axis runs on without it. Under the
drawing the dead ends are said in figures: the longest unbroken stay in one place,
a level not raised for a week or more, and the longest stretch of a week or more
that no line of the story covers.

Where someone was is read from the chronicle's arrivals. Level, purse and the
states held are read from the **day marks** the simulation keeps (`Player.days`):
one 8-byte mark the first time a person is asked what to do on a day, with their
level, their purse and whether they had a home, a lasting wound, a wound gone bad
or a broken nerve as the day began, and whether they were drunk at any hour of
it. The ground colours are four steps of the colour of a place (`data-ground`):
safe ground, field, labyrinth, and a boss's room in the colour of its boss.

### Who knew whom

A person's sheet has a block of the **people who mattered** to them
(`a2_analysis::ties`, `report/ties.rs`), ranked by what passed between the two and
never by how often they met. Each kind of thing that passed counts its kind's
authored significance, less the commoner that kind is in this world (as a notable
work is weighed: times `(limit + 1) / (limit + times)`, the limit one for every
ten people), and counts once more each time its count doubles; so the one rescue
of a world outweighs any number of refusals in a world where everyone refuses
everyone. Talk is counted and weighs nothing. What passes is read from chronicle
events that name both: becoming friends, hunting in one party, a rescue and who
was rescued, running and leaving someone on the ground, a fair trade, knowledge
sold, a word kept or broken (to the other party of the agreement), a refusal,
moving in and out of a shared home, mourning, tending wounds, a falsehood found
out, an outing, a lesson, an heir named and a home left. Each is told from the
side of the person whose sheet it is.

- **The drawing**: the person in the middle and the first twelve round them, in
  rank order clockwise from the top. A line's weight is the tie's and its colour
  and stroke the sort of its weightiest part (friendship, care and company; one
  party; a shared home; trade and promises kept; harm; loss), named in a legend of
  the sorts drawn. A dot is a link to that person; a hollow one has died.
- **The rows**: the first six, each with whether they are a friend, whether they
  died and whether this one outlived them, how often the two talked; how this
  person stands toward them now (warmth, trust and respect in the scales' words
  and the day they last met, or that the record no longer keeps them); and the
  three weightiest things that passed with how often and on which days, followed
  by a chip for any notable work among them and for kept fights both were in.
- **The groups they were of**: each company, household and raid, linked.

How people stand is read through `ties::standings` and nowhere else in the page.

A **group** has a sheet of its own. A company (`c` and the event id of its first
hunt) is one exact roster that hunted in one party at least four times, each hunt
one `party-hunt` event: who they are and how each stands, where they hunted and
how often, the fights won, the kept fights of exactly these people, the other
rosters that share two of them, and how it ended (still one party at the tab's
moment, one of them died, one walked away from a party, or nobody did either and
they have not hunted since). A household (`h` and the dwelling's id) is a home
that has held two people at once: beds and rent, who lives there, every stay from
when to when and how it ended (the twenty-four longest in a dormitory), and what
else the chronicle tells of the home. Leaving a home nobody else lived in is not
recorded, so such a stay says only the day by which they were gone. A raid's
company (`r` and the raid's id) is whoever was at its muster: under whom, where,
against what, after how many calls that mustered nobody, who walked away, how it
came out, and the boss fight, which is what the company did together.

After its chapters a tab lists its notable groups under `#groups`: the six
companies with the most hunts, the six households the most people have lived in,
and every raid that mustered.

### Why it happened

Every chronicle event carries the reasons its first actor was acting on. What
they were choosing between is not part of a run: a decision's scoring is
regenerated by replaying it with tracing on (§4). Default `worldlab world` and
`make run` histories use the recorded causes and reasons without replaying the
simulation to recover alternative choices. They say when options were not kept.

Run `worldlab keep-decisions RUN` to recover the scoring for the decisions its
page links to, **at most 8,000 a run** (`decisions::BUDGET`). The command replays
stored day boundaries on the tools' workers, writes `decisions.bin` and refreshes
`history.html`. This is additional simulation work and can cost more than the
original run. It changes neither the saved outcome nor the chronicle. `history`
reads those scores when present and replays nothing.

A kept decision is cut down to the four best ways of going on that were open,
the one chosen wherever it ranked, the four heaviest terms of each, how the way
in hand stood against the best other, the three best ways of living, and the
beliefs it rested on as they were held, with what was so in that minute where
the pack can say and whose word each was.

- **A why** (`y` and the event's id) follows every line of a life story whose
  evidence holds an event its person did with reasons recorded, and every listed
  notable work of the same kind: a small `why` after the line. Its sheet tells the
  event, then *what they were choosing between*, in sentences without figures:
  when they decided and how many courses were open, what they chose and went on
  to do, whether it was a clear choice over the next best, a close call or kept
  against something that looked a little better (a course under way is kept
  unless another is clearly better, `method-margin`), and the consideration that
  decided it most, a link to the trait where it reads one. Under the sentences every kept option is a dot on one
  line, better to the right, the chosen one filled. The figures (how many points
  apart, both scores, the margin, and a row for each option with its score and
  the considerations that counted most) are behind a disclosure. A method and a consideration are said in the pack's own words
  for them (`says`).
  Then *what they believed that mattered*: each belief the decision used, what was
  believed, whether it was true then and what was so, and whose word it was. Then
  what was on their mind when it happened: the reasons recorded on the event. The decision behind an event is its
  person's last one made before the event was recorded, within the longest an
  episode runs and an hour.
- **A death** (`d` and the player's id) has a sheet for every one of the dead,
  opened from the first words of their own sheet, from the death's line in their
  life story and from its square on the timeline. It says when, where and what
  killed them (a creature, a boss, or what the chronicle tells of a wound), then
  says plainly whether it followed from a false belief: what they took the place
  for against what it was, and whose word that was (someone's, a book's, or their
  own reading) and since when. Then the chain backwards from the last blow: the
  kept fight, or that the run did not keep it; who was with them and what each
  did (left the fight, ran and left them on the ground, died too, stood to the
  end); what was still on them and what they had run out of in the half day
  before; when they came to the place, or that they died on the way and from
  where, and what they were set on since when (with its why); what they believed
  of its danger, with what confidence, against what it was. Then their decisions
  of the last half day as a table (when, what they went on to do, what they were
  set on, the next best and the margin), the earliest of them in which another
  choice was scored within the margin said in words with what kept them to
  theirs, and the last one's options in full.

What a history cannot tell here: a follower's own decision is to follow, so the
choice that took a party somewhere is its leader's; a belief no decision used is
not checked against the world of that minute; and the equipment someone died in
passes to whoever takes it up, so a death sheet tells what remedies were still on
them and not what they wore, which the kept fight's sheet has when there is one.

### What people knew

`a2_analysis::knowledge` reads what the run kept of who learned what
(`report/knowledge.rs` words and draws it). A person's beliefs are read through
`knowledge::held` and nowhere else in the page; a fact is said the same way
everywhere (`report/facts.rs`): its kind as a term and what it is about in
brackets, `zone danger of West Field` (and `deed of Agil: Kept word` where it is about two things), and a value by its type (`level 5`, `so`, a
place).

A **fact of note** has a sheet (`f`, then the fact kind's id, `x` and each of its
two arguments). Every fact the pack tracks that anyone ever learned has one, read
from the propagation record: a hidden place, a hidden water, a chest not yet
opened, a boss's pattern, that a boss has fallen, a raid's meeting. So does every
fact of two kinds the pack does not track, where a key falls and how a creature
fights, read from who holds it at the tab's moment (a belief keeps when and from
whom it came), which says so and cannot tell whoever has since lost it. The sheet
opens on who first held it, when and how, how many of everyone came to hold it,
how many never heard and how many hold it now; then how often it was told and
taken in, and every sale with seller, buyer, day and price. **How it travelled**
is a tree on the scale of the run's days: a row for each of the first thirty-six
people to hold it, a dot on the day they first did, and a line down and across
from whoever told them, dashed where the telling was a sale. A filled dot came by
it with their own eyes; a dot ringed in red was later seen by its holder to be
otherwise. Each dot opens its person, and its tooltip says the day, from whom and
for how much. **Who heard it wrong** lists whoever was told one thing and then
saw another for themselves, with both values and days; **what acting on it cost**
lists each harm the world attributed to acting on it when it was not so
(`misinformation-harm` and the `wrong-belief-use` it cites): who, what they took
it for against what it was, the strength lost, whether they died of it, and
whose word it was.

A person's sheet has a block of **what they knew**: the facts of note they hold in
the order they came to them (day and from whom, six told and the rest counted);
what they hold that is not so at the tab's moment, the surest first, each with
what is so and whose word it was, counted against everything they hold; what they
sold, to whom and for how much; how many tellings of tracked facts name them as
the teller; and the tracked facts they were the first of anyone to hold.

After the groups a tab has the world's knowledge under `#knowledge`: the
best-kept secret (of the tracked facts the pack calls secret, the most days of
people not knowing it since it was found), the most-sold fact, the costliest
falsehood (or that nobody is recorded hurt by one), whose word was most often
found false, and who was most often first to know. The section lists no facts of its
own; each fact's sheet opens from the cards and from the sheets of the people who hold it.

### Where it happened

Under the economy each tab draws the floors it has reached (`#places`;
`a2_analysis::places`, `report/places.rs`). A floor is a **schematic** laid out
from the pack alone, so it is the same drawing at every moment: its first town at
the left, each place it is walked over in a column by how many ways it lies from
that town, and its labyrinth and boss room as one column at the right, read from
the foot up with the boss room at its head. A way between two places is a line: a
hidden one dotted, a closed one dashed in the boss's colour, and both say in
their title how long the way is and what a closed one waits on (a boss's fall, or
someone standing on the floor it leads to). A way off the floor is a short spur
with the floor it leads to. At the tab's moment a place is a disc tinted by its
ground (the four steps of the lifeline), as large as the people in it, with their
number inside, and a small square under it for each who died there, eight to a
row, the same square as a death on the timeline. A place is a link: its tooltip
adds how many are there, how many died there and how many hunts it has seen, and
a click opens its sheet.

A **place's sheet** of open ground (a field, a labyrinth level or a boss room) that any
recorded outing went through opens on **the routes through it**
(`templates/place-routes.html`), drawn on the same ground as an outing's route
(`report/strata.rs` is the geometry both share): safe ground, the field and each level
of the labyrinth the outings stood on, with a stop for each place of the floor they
stood in, left to right from the highest ground down. Every way two stops were walked
between, in either direction, is one stroke whose width and opacity rise with how many
outings walked it, against the busiest, so a worn corridor is thick and a rare one a
thread; it opens the weightiest outing that walked it. The place whose sheet it is is
ringed. Beside each stop, where the deaths are: a square for each of those who died
there (six at most, then a mark that counts the rest), opening their death; and the fights
of note, a boss's fight as a ring and a fight that was lost as a dot tinted by how it
ended, three at most, each opening the fight where the run kept it. Every mark says what
it is under the pointer. Only outings whose path the run kept are read
(`a2_analysis::places::traffic`), and only the latest 2,000 of them, the note under the
drawing saying so when it applies. A place no such outing went through, and safe ground,
have no drawing. Where the drawing marks all of a place's deaths, the place's facts no
longer list them again.

It then gives its ground, level band, how many have ever stood there
and how many are there at the tab's moment; what lives there (each group of its
encounter table with its creature, how many, their level and its share of
meetings; meetings an hour, and how many groups stand at once and return an
hour); who hunted there most (the first five by hunts, with the fights won on
them) of how many hunts by how many people; who died there, the day and of what,
each opening their death; what is to be found (each chest and who opened it, each
water with the hours fished, the fish landed, its named fish and what rises
there, each view and how often one was found, each hidden way); what is sold and
lived in (each vendor's stock and prices, the inn's bed, the tavern, the homes
and how many live in them, and its households); how dangerous the living take it
to be against what it is (how many hold a belief of its danger, the least, the
middle and the most they take it for, what it is and how many take it for less,
with a bar for each level believed and the level it is in the accent); and its
own chronicle: the eight weightiest things recorded there, deaths apart and two
of a kind at the most, in the order they happened.

### Words before numbers

A number is shown only where the reader could act on it: col, a count, a level, a
plus, a day, hours, an id a command takes, and vitality and damage in a fight's
summary. Every other quantity of a person is read on a **scale**, a ladder of words
authored in `content/rules/world/scales.kdl`, and `a2_analysis::scales` is the one
place that does the reading. A reading is short where it stands (`II (Journeyman)`
on a ranked scale, the word alone on any other: `fond`, `battered`) and is a mention
of the scale's codex entry; its tooltip line gives the figure ("Journeyman: 200 to
399 of 1000; Haru Sato stands at 312."). Skill proficiency, health, fatigue, stress,
a habit's hold, and warmth, trust and respect toward someone are read this way.
Carried stress is counted against the most the fight rules' stress gauge holds.

A rule's coefficient is kept in thousandths and said as a percentage, with one
decimal only when it is needed (`70%`, `12.5%`), or as a multiple where that reads
better ("2 times as long"). A line a rule draws on a scaled quantity is said as the
scale's word with the figure beside it ("Journeyman (300 of 1000)"). The page
prints neither `‰` nor a bare figure out of a thousand, with one exception: the
calculation view under a blow keeps every figure of the engine's trace.

### The codex

`report/codex.rs` is the one place that names and explains a term. An explanation is
derived from the compiled packs the run was saved with, never written per entry: a
status says how long it lasts and stacks, what it changes and does over time, and
everything in the pack that causes or ends it; a technique gives its timings, cost,
effect and what each tell looks like and when; a gauge its maximum and drift, then
the statuses its thresholds hold. A condition opens with its authored line and how
long it lasts, then its slot, what it changes while it lasts ("tires 1.5% slower
per grade", "+1 perception in a fight"), its in-a-fight line with the status its
bearer enters a fight in, what it becomes when it runs out, what it follows and
which habit's absence brings it on. A habit gives its line, how much each use and
each day move it, where tolerance and dependence begin on the habit scale and what
going without then brings on. A scale gives its line, its words from the least,
and each rung with the figure it begins at. What the opening paragraph says the rows
below do not repeat. A pack with more of anything is explained without a change to
the report. Only what no pack defines is worded by hand, in the tables at the end
of that file (how a change to one of a person's stats is said; the engine's own
notions such as margin, graze and posture; the roles it gives gauges and stats it
knows by role; the report's vocabulary), taking their numbers from the pack's rules
and the world's tuning.

Explanation text is written once as prose that knows which of its words are terms.
Words it does not mark are read too: any status, wound, gauge or stat a passage
names is linked (outside what a telling quotes; an entry never links to itself).
Techniques, weapon families and body parts are linked only where the explanation
says which it means. Chapters, standings, lives, entity sheets and fight sheets
name terms through the same call, so a term reads and opens the same everywhere.
World things and their fighting counterparts point at each other: a monster's sheet
links the kind of combatant it fights as, an item's the weapon or armor it is in a
fight, and back.

### A player's sheet

A player sheet holds key facts (for the living, health, fatigue and stress as their
scales' words), slotted skills each with its rank and word, the conditions carried
(title, grade as a numeral where the condition is graded, hours left), habits with
how far each has hold, how many people they know and of how many they know their trade,
where they were last seen and that they are dead, their map (the places they have stood
in and the count of ways they know, with any barred when last seen), injuries carried,
the kinds of fact they hold beliefs in, who they
are, a work block and a living block (below), the people who mattered to them (above), the life
lifeline (above) and the life
story as a dated timeline, the things of note they made and carried (above), the equipment they have on (weapon, armor, a made part
if worn; what else they own is not equipment) and their pack when not empty. Significant battle beats in a life story or chapter
show a fight chip (kind and result).

The **work** block (`report/livelihood.rs`) gives the trade they follow and the day
they took it up; one row for every field they worked in, with their place in it
("2nd of 8") and the same figures the player directory shows;
the best three things that carry their name as maker and their best three
catches, each with its grade in the scale's word; and what they have to work
with (bulk by stock, made parts, recipes known). Fighting has no row: the
sheet opens on the rank. The **living** block gives meals and the days that
had one, cups and drinks, nights by where they were slept, and the col that
went on food, drink, beds and rent. A row with nothing to say is left out, and
so is a block with no rows.

### A fight's sheet

A kept encounter opens as a large dialog, four fifths of the window wide, scrolling
inside; its heading names what it was against and its kind line the kind of fight
and the day. At its head is the battle summary: the result and where, how long it
ran, whose blow felled the last to fall; one row for every combatant on every side
(those the fight's script brought in mid-fight included) with vitality at the start
and end out of its most, how they left (alive, down, dead, fled, yielded), damage
dealt and taken, and kills; then, for every combatant who struck, was wounded or had
a status put on them, one row of who did what to whom: the techniques they struck
with and how many landed, the wounds they took (part, wound, and who or what left
it) and the statuses put on them (by whom, by a wound's own effect, or as a gauge
ran out; a status someone chose for themselves is not done to them). Vitality and
kills are the re-resolved outcome's own. Damage is added up from the log as the
engine counts it, a blow counting for what its target had left; if a pack ever lets
vitality change between blows unannounced, the summary says its totals do not add
up rather than pretending they do.
The summary also gives XP, Col and item loot to each recipient, taken from the kept
fight's award receipt, and shows vitality restored alongside damage. Damage amounts are red;
above-usual hits are bold, and the fight's extreme hits are bold with a glow. Restored
vitality is green, with the same relative emphasis.

Below the summary: who went in, each with the strength they entered at as a word
of the health scale and any status they entered in because of a condition
("enters hungry from Hungry"); expanding one gives the shares of strength below
which they drink and leave, the draughts brought and old wounds. Then comes the
fight as the battle narrator tells it from the record resolved again: a headline unless
its sentence is already in the summary or full narration. Blow by blow is shown first;
the summary can be switched in. Steps sit farther apart as their tick gap grows, at four pixels
per tick up to a 32-pixel cap; steps from the same tick stay together. A faint rail
follows each step through the telling. A blow that wounded opens onto its own calculation (margin,
guard, armor, wound) taken from the engine's trace, never recomputed. The blow by
blow also says what each blow did, in the sheet only; the narrator's words are
never changed. A sentence telling one landed blow that ends on whatever was struck
continues with its outcome ("... clouted the Kobold Lord's left arm for 6 blunt
damage, leaving it staggered.": the vitality delivered, in the damage channel's
name, and the statuses put on the target, "leaving them" when the status reads as a
state and after a semicolon when it does not). Any other sentence (a miss, a fall,
a status of its own) keeps its words and is followed by a muted tally ("6 pierce ·
shaken"), or nothing when nothing was dealt. Damage no sentence accounts for, such
as venom ticking, is said between the blows it fell among, so the blow by blow adds
up to the summary table. A boss attempt has the same sheet: its chip reads "Boss
battle" (or "Raid battle"), the boss is named rather than counted, and the telling
carries the turns the fight took (the lord drawing back behind his guard, his
sentinel arriving, the tail broken, whose blow ended it).

Inside a fight's telling every entity and term is a link: the headline, summary,
blow by blow and each opened calculation. The narrator marks which words name a
combatant, a kind of creature, a piece of equipment, its maker, or a term of the
rules (a status, wound, part, technique, gauge, stat, channel, tell, or an engine
notion such as a graze) and says nothing about pages; the report decides what a
mention becomes. A fighter is a player link; a creature, the boss or its guard a
creature sheet; a weapon or armor that went in links to that very item through the
bridge's key, or to its kind when no piece is known; what exists only in the battle
rules, such as natural weapons, opens its codex entry. Only the name is the link
("the", ordinals, possessives and pronouns stay plain). Authored prose often tells
a thing without naming it ("the venom took hold"), so each step also carries small
tags for the techniques, statuses and wounds its events account for that its words
do not name. Status mentions carry their authored status name for a restrained battle-sheet
effect: Flowing breathes with a cyan glow. Rendering a telling with no resolver gives
exactly the text it always gave. Life stories link the players
and places they name, and lines taken from a
fight link what the fight's telling does. Titles are attributes and cannot hold
links; a term's tooltip is read from its sheet and so has them. Repeated evidence
for one fight produces one chip per biography line and per chapter. Routine fights
have no retained battle detail. Run-wide XP and levels come from the final body state;
each kept fight also records the XP, Col and item loot it actually awarded. The chronicle
contains no level-up events.

### The page's parts

Presentation lives in `crates/worldlab/src/report/`: `style.css` (the design
system: scales, light and dark color roles, components), `app.js` (the one small
embedded script, which knows nothing of kinds: a mention names a key and each
tab's library holds one entry per key), `sheets.rs` (mentions and the library),
`codex.rs`, `fight.rs`, `board.rs` (field rankings for the player directory), `works.rs`, `things.rs` (the story of a thing), `livelihood.rs` (the work
and living blocks of a person's sheet), `economy.rs`, `timeline.rs` (the run's timeline and a life's), `ties.rs` (the people who mattered and the groups),
`why.rs` (whys and deaths), `knowledge.rs` (how facts travelled and what people knew), `facts.rs` (a fact in words) and
`places.rs` (the floors as maps and a place's sheet). The page follows the reader's color scheme and reduced-motion
preference, reads as plain text without the script, prints without dialogs or
tooltips, and uses no external assets.

The narrative targets roughly 1,000 words for a developed world; a sparse run
produces a shorter history, not padding. Chapters connect named players, recurring
companions, equipment work, information sales, explicit consequences of broken
commitments and deaths, discoveries and the boss outcome. Career labels alone do not
establish specialization. The selector reuses the observe detectors and authored
significance, chooses a representative cast per pattern and deduplicates
overlapping evidence; recorded losses, economic activity and exploration give
context when no checklist pattern occurs. Routine action lines and internal
consideration IDs stay out.

The ending states what happened, including a stalled or still-running boundary.

## 10. Weekly world series

For a worked three-seed investigation, measured experiment results and the
instrumentation budget, see [Inspecting a stalled world](INSTRUMENTATION.md).

`worldlab weekly RUN` prints the stored series as JSON, including typed floor,
skill, vendor and item IDs, interval flows, holdings and the static price header.
The `columns` object names each fixed-array money, service, flow and stock-price
column; `series` contains the stored evidence. It validates the saved run and
reads its evidence without replaying simulation.

Every saved run keeps `weekly.bin`: the initial state, a sample at each seventh
elapsed-day saved-state boundary, and the final state if it is between boundaries.
Each sample carries its actual simulation minute and its role: initial, weekly
boundary, or final. An unchanged exact-boundary ending reuses the boundary
sample. Interactive saves replace one final tail and its completion frame;
changing state through an external input at the same minute may leave a final
sample beside the initial or boundary sample at that minute. Repeated saves do
not add history per input. Sampling stays outside `World` and never changes its
hash or any controller observation.

For each built floor the series records the living currently there, their level
and purse at p10, p50 and p90, the counts housed, well-fed, hurt and infected, and
the beliefs they hold in total. Empty floors have absent quantiles. Quantiles
use the lower rank `floor((count - 1) * percentage / 100)`; the median is p50,
and p10/p90 are not the minimum/maximum. Housing counts people with a home even
while away; fed means holding the active well-fed condition, and hurt includes
lost health or a retained injury. Dead estates do not enter living purse or
belief measures.

The five crafts, fishing and first aid each record their living practitioners
and output since the preceding sample. A practitioner has the skill slotted or
has adopted a career requiring it, counted once. Output differences come from
all retained lives' cumulative counters, so death, moving floors or changing
careers cannot erase production. Craft output counts finished works, fishing
counts catches, and first aid counts wounds dressed; these are different units,
not quantities of a common commodity. The underlying lifetime counters have
the simulation's existing saturation limits. Initial interval output is zero.

Each sample also records the ledger's money sources, sinks and service payments,
and item, stock and part flows, plus the holdings that remain. Item and resource
flows are sparse and use typed IDs; kinds with no flow occupy no entries. The
initial sample accounts for starting ingress; every later sample records the
checked difference from the preceding permanent sample. A replaceable final tail
always uses the last weekly boundary (or initial sample) as its baseline. Loading
sums the flows and checks every sample's money and physical holdings, then
requires the accumulated ledger to equal the final snapshot's ledger.

Town service fees and vendor shelf prices are authored values before bargaining,
static within a pack, and stored once in the series header. Bulk stock prices
are the current calendar week's runtime market quotes, in `Stock::ALL` order,
and stored in each sample; a town with no bulk market has no quotes. The elapsed
sampling week and the market's calendar week are distinct.

The required header binds the series to its content and battle fingerprints,
seed and retained population count. Frames have checksums, and a completion
frame binds the final sample to the saved world's time and hash. Loading refuses
missing completion, damaged frames, unordered samples, skipped complete weeks,
unbalanced output or ledger differences, or a final sample inconsistent with the
snapshot. Resuming a writer verifies the completed series against its saved world
before further inputs are applied. The writer holds one permanent sample, its
cumulative ledger and the pack-bounded metadata; no history is retained in
simulation state. Disk growth is one compact sample per week, plus the
authored-price header and at most one replaceable final sample.

With the shipped three-floor pack and 200 players, the encoded authored-price
header is 1,810 bytes and the initial state with starting ingress is 430 bytes.
A later unchanged-state sample with no new flows is 175 bytes. Each frame adds
36 bytes for length and checksum, plus the frame's small variant tag; a run with
initial, day-seven and day-fourteen unchanged-state samples totals 2,812 bytes.
Active weeks add entries only for item and resource kinds whose flows changed.
These are serialized disk costs, not resident allocation measurements.

## Bands and guilds

`worldlab guilds <RUN>` prints each persistent company's founding, joins,
departures with reasons, dues, policy changes and movements of purse and store.
The history page gives a card to each of the twelve largest companies still together
with more than one member (who is in it, when it was founded, what its purse holds)
and names the rest, ended or dwindled, behind a disclosure. Each opens a roster,
address, holdings and chronological history: what happened to the company itself is
in view, and the promises sworn to it wait behind a disclosure. A person's sheet
links every band they were of. These readers
only reconstruct typed receipts and never advance a simulation.

The text client accepts `found-band <PLAYER>`, `leave-group <cost|leader|company|fear>`,
`group-policy <DUES_TENTHS> <by-turn|by-claim|to-the-store>`, `give-purse <COL>`,
`pay-from-purse <PLAYER> <COL>`, and `group-stow` / `group-take` followed by a Bundle
JSON object. The corresponding acts and `membership` proposal have the same wire
shape for external programs and the native controller.

Fight telling takes its shape from the first principal side, uses tide-sensitive
phrases, and gives local turns room for a named witness's reaction. The kept fight
sheet includes how the sides met (with the recorded notice calculations and first
moments behind its line), a tide strip, and causal gauge chips. Three inline changes
are shown beside each step, followed by an overflow count. A sentence that says
only that a gauge moved is left out of the telling until the reader ticks the box
above it, and has no chip of its own; the full ledger remains available below,
behind a disclosure that says how many changes it holds. A fight nobody turned,
with nothing recorded of anyone's heart, has no heart panel. Authored mechanic notes
appear once per fight. Nerve rows show outlined greyscale start and end bars, low
values with five pips and accumulated stress; per-step stress chips retain the
specific gauge event's cause. Participant views hide other fighters’ exact gauges
and opening inputs; the chronicler sees all of them. The roster records approach,
what was in hand, and stress before and after the fight. The heart panel attributes
the sustained turn, largest lift and earliest loss of heart.
### Nerve inspection

Person sheets include a five-shade outlined bar, the run's grey course with
break/hold notches, the five largest strains or reliefs, and behind a disclosure
what the tests left: one row for each way of life with the grade it reached and
when and from what it first came, every deepening behind the row's tooltip.
Fight rosters show entry and returned stress. Expedition pages have a row per
member: entry and after bars, and between them the stress at each recorded stage
as one small line. The Floor guide's player column can sort by the three nerve measures: the
most stress carried, tests held through strain, and marks left after reaching all
five levels. Metrics expose current levels,
per-level tests, retests, deepened marks, source strain/relief totals and deaths
within one day of a break. Source events have zero narrative significance and
retain typed causes; reporting indexes the chronicle once for each saved report.
Biographies and recognized world history have a Nerve chapter; crossings, marks
and explicit leader choices use chronicle evidence.

## Saved-run validation and report presentation

Saved runs validate invariants at each day boundary before printing completion or
writing a checkpoint. Snapshot writers validate state before writing, restore full
snapshots against the same packs, and require an identical hash. A bad causal
reference reports its chronicle kind, event and source; causal links are supplied
through the recorder rather than added to a receipt afterwards. These checks catch
invalid state before the history reader reaches the final run.

Nerve and tide charts use the report's paper, ink, typography and panel roles in
both colour schemes. Nerve charts label time and strain and distinguish hollow hold
markers from filled break markers. Karma has a centred, signed scale. Band
histories use the same chronological treatment as a person's story.

The panels after the chapters run from what was done to what was said: works,
expeditions, companies and households, bands, names and luck, what the world knew,
things, and last the small wonders. Each shows what ranks and leaves the rest to
the sheets it opens:

- **Fame and karma** has a card for the most famous by Fame level, a drawing of
  everyone's hidden karma as columns either side of zero with those below it
  named, and the last Registry posting (one list for towns that posted the same
  names) with the weeks each name has been posted. The chance ceilings are
  behind a disclosure. Under them is the crime ledger, which shows the reader acts no one in
  the world discovered. It is curated, not exhaustive: Wanted names, Thefts, Bribes and
  accusations, and Duels and killings are each an open disclosure with a strip of
  figures over every act of the kind, the five most notable as lines, and "and N more".
  Notable means the largest haul (col plus shop price of what was taken, then most
  witnesses) for thefts, the largest sum for bribes (refused offers included) and the
  heaviest accusation for postings, the most dead then most watched then most famous for
  fights, and Red before Orange then the largest open bounty for the wanted. A line is a
  day, who did what as links, small facts, and an outcome badge: green where the harm
  was answered (caught, refused, atoned, yielded), amber where it was part answered or is
  open (seen, broken, removed, survived, drawn), red where it stands (got away, taken,
  posted, killed). A kind with nothing in it is not shown, and a history with no
  wrongdoing has no ledger.
- **Small wonders** are cards in the order they were first seen.
- **A person's renown** is a table of what they are known for, how often they did
  it, how many living people believe it (and how many wrongly, and on which
  floors once it has carried past one) and who first held it. Judgments of one
  kind and size are one line with their sum; fortunes say their lean; what
  people make of their luck is a count each way. A part with nothing in it is
  not headed.
- A person's sheet has no journal of firsts. A discovery is rare (the pack's `whimsy`
  rules) and is told as a line of the life story; the ways of life a broad journal
  earned are among the person's other aspects under Character; what they were first to
  taste, land and gather are rows of Living, each thing with its picture. Nothing says
  who else found a thing first.

Good and ill are tinted, lightly. A trait says which it is by the sign of its
`weight`; a way of life a nerve test left, which weighs nothing, is good when the
test was held and ill when it broke. Its mentions, sheet and tooltip wear the
tint, a temperament and anything else that leans neither way is left the colour
of the text, and strains, reliefs, judgments, fortunes and deeds (by their
`regard`) are tinted the same way. So is a figure read on a scale that says
which end is `better`, where it reads in the good or the bad third of the scale:
`cold`, `wary`, `exhausted` lean ill and `devoted`, `hale`, `fresh` lean good. Facts that take a line to say are ruled rows
with the label beside the value; only the few figures a sheet opens with are
boxed.

A tab tells one floor's stretch, and is laid out so that a tenth floor reads as
easily as a first:

- With more than one tab the floors are a menu on the guide that shows the one
  in view, not a row of buttons.
- A tab after the first opens on **what changed** since the floor before fell:
  who died, levels gained, the highest level then and now, places found, bands
  founded and the col the living hold, each as a change and not a total.
- On the timeline the floors' lane runs across the whole history, with the
  tab's stretch shaded; every lane under it (the living, deaths, raids, kept
  fights, works and the days) is drawn over that stretch alone and counts only
  what is in it.
- The Floor guide modal groups each column by floor and only lists people,
  creatures, places and bosses reached by that tab.

- A later tab says what **changed**, not only what stands. The rank graphs in
  the Floor guide's player column include snapshots through that tab, without showing later
  floors. The economy is told for the
  stretch alone, every count and flow as the difference from the tab before
  and the prices of the weeks between, with the whole run behind a disclosure.
- The Floor guide's player column lists everyone in that tab, can be sorted by each field,
  and searches by name. With one snapshot, its graph traces levels over days; with several,
  it compares the selected rank across the floor snapshots through that tab.
- Everyone a tab lists has the full sheet. `FULL_SHEETS` in `report/sheets.rs` is the knob for
  the size of the page and is unbounded by default; set below the number of people, only those
  the page itself names, in its story, its panels and the first thirty of the Floor guide's
  player column by XP, and within its first places in the standings, have it, and everyone else
  a brief one (who they are in a line and their figures) that says it is brief.

The guide's links are three short lists: the run at a glance, its story, and its
records. Chapter and panel titles are plain nouns.

**A work record** (`q`, the player's id, `x` and the skill's; `report/craft.rs`)
opens from someone's figures in a craft, in the player directory and on their own
sheet: what they made that the run still holds, by kind and grade, each named
piece a link. Work of the lowest grade is counted behind a disclosure and is not
among anyone's best works; the directory includes every worker when sorted by
that craft, including those whose best is the lowest grade.

Prose says a thing in words and leaves its figures behind a disclosure or a
tooltip. Three drawings carry what lists did:

- **Every life in small** (`report/lives.rs`) is beside the first two hundred
  names in the player directory: their level from the start of the tab's stretch to
  the history's moment as a
  stepped line on scales the whole column shares, a dot at the end for the
  living and a red tick where a death ended it. Read down, the column shows who
  climbed, who stalled and when the dying came. A row says who has died by
  the mark on the name and the tick, not in a word.
- **Sparklines** (`timeline::spark`) sit beside a name where a figure is really
  a course: how loudly the Registries posted a name week by week, and the stress
  of the most worn over the run. Cards and stat tiles have a rule and no box.
- **A death's last half day** is one strip above its chain: where they were as
  bands tinted by ground, their stress as a line, and a tick for each decision,
  the close call in the warning colour, ending at the death. Whether any of
  those decisions was a near thing is said in a sentence; the table of them is
  behind a disclosure.

A chronicle line says an injury as its part and wound and a goal or career in
words. A fact is named as its kind and what it is about (`zone danger of West
Field`).

The dead are marked wherever they are named, as things stood at the tab's
moment: a hollow dot, quieter ink and a dagger after the name, and the same on
the head of their sheet. A mention inside a shared entry takes this from the
tab's player directory, as it takes its rank.

On a floor's map each of the dead is a square of its own under the place where
they died, and opens that death; pointing at it says the day.


Guild reporting uses `a2_analysis::guilds::page`: typed roster ranks, own standing components and stress for the observer, works and upkeep state, published commands, public stances, and recorded plot edges. `guilds <RUN>` retains the typed history query. Rendering is adapted to the current report templates when concurrent feature branches are integrated.
