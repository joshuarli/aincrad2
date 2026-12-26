# worldlab: chronicle, inspection, experiments

`worldlab` runs simulations, reads their histories, explains outcomes and compares rule sets
across many seeds. The default build is headless. Add `--features presentation` to the Cargo
build for `history`, `keep-decisions`, `prose`, `motive`, `episodes` and `notable`.
That feature is not needed for
simulation, replay, `summary`, `stuck`, `trace`, `sample` or `bio`.

`worldlab --help` lists every command and flag, with a description and an example
for each and the owned-tool footer at its end (each subcommand's `--help`, and a bare `worldlab`, print the
same text; it works offline); this document says what each does and what the saved artifacts hold.
Sources are in `crates/worldlab/src/`; the chronicle and story readers are in `crates/analysis`
and `crates/story` ([STORY.md](STORY.md)).

Build and loop: `cargo build --profile iteration -p a2-worldlab` writes `target/iteration/worldlab`. The tiers,
reference runs (`make refs`) and disk notes are in [OPERATIONS.md](OPERATIONS.md#development-loop); Makefile targets in
[STRUCTURE.md](STRUCTURE.md#6-makefile).

The native tools use scoped standard-library workers for independent
work: `batch` runs its seeds and its replay and duplicate-run checks concurrently, and
`cargo xtask determinism` its seeds. Workers are capped at four by default (fewer on a smaller
host); `A2_WORKERS=n` sets the count and `A2_WORKERS=1` gives serial work on a busy host. Batch
compilation shares immutable `Arc<Content>` and `Arc<BattlePack>` packs across seeds. Results
keep seed order, all seed jobs finish before the first error in seed order is returned,
completed run directories remain after a failure, and aggregate files are written only after
every seed succeeds. Under `--profile exercise` seeds run one at a time so their costs compare
with the lone-seed budget. Release timing should use one worker on a quiet host. Memory and the
shared-world design are in [PERF.md](PERF.md).

## Releases and experiments

`worldlab experiment freeze PLAN.json -o BUNDLE` freezes identified releases, the consumer
executable and a complete digested experiment request; `experiment run BUNDLE -o OUTPUT` executes
it offline; `experiment report BUNDLE OUTPUT` checks retained outputs and rebuilds
machine-readable `evidence.json`. They work in the source-free consumer build
([RELEASE-WORLDLAB.md](RELEASE-WORLDLAB.md)). The [experiment contract and JSON
example](../experiments/README.md) describe fresh confirmation seeds, explicit gates and complete
failure accounting.

`worldlab policy-capture --control MAIN-BUNDLE RUN day:N|floor:N FROM UNTIL FLOOR OUTPUT [--players ID,ID,...]` replays a saved native
checkpoint and exports bounded samples of actual agent decisions. Times are absolute simulation
minutes, with at most three simulated days of observations per capture. Capture does not modify the run. The corpus names the source executable, the capture
executable, the source packs, and both ends of the replay. Where the end coincides with a
retained daily snapshot, a different replay hash fails capture.
Use `--players` to sample only known callers, signers, and prospects across floors;
otherwise capture spreads a capped sample over the target floor and its neighbors.

`policy-prefix --historical` and `policy-transition --historical` take the same six
arguments without `--players`. Start at the exact checkpoint minute on its current
frontier. A prefix ends after at most 720 minutes; a transition ends at exactly
2,880 minutes. They validate the resulting world, emit start/end frontier state
and boss counters, and write a capped decision corpus for replay. Neither
requires the resulting state to match a historical outcome: the executable may
carry a different policy from the one that made the checkpoint.

For native balance screens, append `--boss-draws 64` to `policy-transition --historical`
or `diagnose-from`. Select the same 64–256 draws for both arms before the screen.
The report replays every settled boss attempt from its retained setup, verifies the
original digest and clear, and reuses keyed alternate draws for the same world seed
and boss. It reports observed outcomes, fight-win and boss-clear frequencies, the
sum of clear probabilities across all attempts, and the sum of win probabilities for
floor-boss attempts (one floor step per win). It also gives the floor-only sum using
clear probabilities. The overlay never applies the alternate results: retries count
separately, and later trajectories after alternate wins or losses are not
marginalized. These scores are not forecasts of distinct bosses cleared or final floor.

`policy-checkpoint --historical` takes the same arguments with equal minutes. It
probes up to 64 qualifying actors in player order, frontier first then adjacent
floors. It freezes their subjective observations and computes hypothetical turns
without advancing the scheduler or applying turns. Replay compares policies on
these fixed inputs; it does not measure future wakes or changes to observation generation.

`worldlab policy-capture-frontier --historical RUN FLOOR NEW-OUTPUT-DIR` starts at the retained
preceding floor clear. It writes six-hour JSON corpora through the frontier clear or 15 simulated days,
whichever comes first. Each shard captures all native decision wakes on the frontier at the authored level
minimum or above, plus wakes of organizers of live calls for its boss. It fails rather than silently sampling
if a shard exceeds 768 decisions. This is an explicit checkpoint replay, not a matched current-main control:
the seed's saved executable need not be the capture executable. The final shard is bounded by resolution or
the time limit; a missing success line means the preceding shards are only partial evidence.

`policy-eval --historical CORPUS RUN/release --position` adds the actor's held standing boss,
recovery predicate, exploration targets, and usable routes, prior visits and risk to known places on
the corpus's floor. It does not introduce an ascent option or simulate a subsequent wake.

`worldlab policy-eval --control MAIN-BUNDLE CORPUS RUN/release [--tuning VARIANT-RELEASE | --notice local|previous-gate]` applies the production
agent to the frozen inputs; build the command with a code arm to test changes to the agent itself.
Run from the campaign Git checkout with an updated `origin/main` ref. Create `MAIN-BUNDLE`
with `experiments/bench.py freeze-main`; the saved run and corpus capture must both use that exact
executable. Explicit `--historical` can replace `--control MAIN-BUNDLE` for inspection of old
runs and corpora; it does not certify them as controls.
The standalone `--control` check reads the current ref. For paired balance
screens, [freeze both builds](../experiments/README.md) and check both turns
on a shared corpus before admission. An admitted `bench.py run --resume`
uses its original frozen pair even after a fetch advances the ref.
For a tuning arm, only the tuning and curves can differ. `--notice` runs a separate conditional
comparison: at eligible sampled locations, assume the player read the live posting and recalled
its time and place at that wake. Regenerate potential signup offers using the production storylet
matcher; a newly visible offer is conditional on cooldown. It adds neither known routes nor
nearby people. This can evaluate a candidate opportunity but not predict which players actually
read it or how additional attention would change their perceived company. Replay does not predict new
wake times, consent, or the resulting trajectory. A route that fits the meeting is a necessary
condition, not proof of a muster. The attendance bound intersects sampled intervals
at the advertised start and separates observed consent and scheduled stays from
hypothetical ones. Resolver assessments use the actual muster minute, including grace.
Each sampled wake records the perceived contact, level ask, recovery, signed duty,
known travel time and earliest arrival. A potential recruit must pass the checks on
the same pre-meeting wake; one wake's contact does not combine with another's route
or availability. A qualifying recruit window still does not establish consent.
Treat unsupported cases as uncertain; collect a better
diagnostic window rather than starting a native screen without demonstrated exposure and a
plausible local effect.

`worldlab policy-co-location --historical RUN` reads retained day and floor checkpoints without advancing them.
It counts level-eligible floor and hub populations, settled company during open signup, and reciprocal company
in the production observations at that exact checkpoint. These are point samples, not whole-day coverage or
evidence that both people woke there. Successful formation and attempt receipts come from the saved chronicle.
Each frontier row's `occupation_census` lists qualified prospects other than the caller for each open
field-boss or floor-lord call. Career, active signup goal access, held meeting facts, and contact come from the
prospect's observation; physical floor, level, and travel state are checkpoint measurements.

`worldlab policy-supply --historical RUN` reads the retained tuning trace and checkpoints without advancing
the simulation. Daily counts use the floor-22 boss's authored level gate and include the three levels below
it. XP, deaths and travel arrivals give worldwide and on-frontier supply at midnight. A timed episode must
cover midnight to give an activity; a travel episode distinguishes origin from destination. Checkpoint points
add current injuries and held plans.

## Campaign health and experiment matrices

`worldlab health RUN|BATCH [--json]` reads verified saved runs and writes `health.json` (`format`
2): clear counts and uncertainty, successful clear-day distributions, casualties and skill ranks at
recorded floor clears, current raid shortfalls, fishing yields, first rank attainment and learning
sources, subjective route milestones, preparation losses, recovery and exposure time, food flows
(`meals`), gardens and the balance rows below. Missing clears have no clear-time rank observation;
the dead's retained proficiency is labeled as measured at death; actor IDs in rank lists lead into
`player`, `bio` and `trace`; current readiness and cumulative refusal counts do not reconstruct the
first historical failure.

**Canonical configuration.** A run is canonical when it has 1,000 initial players, floors 1 to 3, a
day cap of 7, 14, 30 or 180 and no exercise profile; anything else is labeled `noncanonical`. Saved
metadata cannot establish overlay or authored-start provenance. Targets: Floor 1 by day 7 in about
90% of seeds, Floor 2 by day 14 in about 75%, Floor 3 by day 30 in about 90%, with 180-day
confirmation on fresh seeds; at the Floor 1 clear about 2% of initial players (roughly 20 of 1,000)
should be distinct living rank II-or-above qualifiers and rank V effectively absent. Rank reports
keep `target_initial_share_milli: 20` and `canonical_target_people: 20`; `target_people` scales the
reference to the saved population, rounded down. The reference sets no acceptance tolerance, and
clear coverage and target labels alone establish no sound clear. Sample sizes and judging are in
[TUNING.md](TUNING.md#3-runs-and-sample-sizes).

**Balance rows.** Each seed and the batch carry `balance`: every gate and watch row of [Balance
markers](BALANCE-MARKERS.md) in authored table order, at days 7, 14 and 30 or floor clears 1, 2
and 3. A seed row names its section, marker, checkpoint, gate or watch `class`, normative `band`,
integer `numerator`, `denominator` and `value_milli` (shares use 1,000 milli-units per whole;
counts, ratios, levels and days 1,000 per unit), observation `status` and band `review`.
`observed_minute`, `early_completed` and `caption` label an early completed campaign's final state
when it substitutes for a later day; a stall or truncation never does.

- An implemented reader with missing evidence reports `status: unobserved`, a null value and a reason; a missing reader
  `implementation: pending`; failed or missing runs `implementation: not-evaluated`. Missing gate readers make
  `gate_reader_coverage_complete` false and no unavailable gate counts as met. Unknown markers, duplicate rows, malformed
  values and invalid checkpoints fail the observation. `review.status` is `uncertain` when a sampled route timestamp's bounds
  straddle its deadline, `not-required` for a nonapplicable `n/a` column and `unsupported` for a watch band needing an
  unsupported comparison (the band is kept).
- Batch rows give `median_milli` among observed readings, observed and unobserved requested counts and met, miss and
  uncertain counts; `seed_readings` keep the original numerators, denominators and absence reasons. Failed, invalid, pending
  and missing requested runs stay in the unobserved count and `non_met_requested_seeds`.
- The `meals`, `gardens`, counter and `harmed` sections come from the passive trace and the final world; the markers that
  read them are in [BALANCE-MARKERS.md](BALANCE-MARKERS.md). `experiments/longevity.kdl` turns off the run's end at the
  highest floor's boss so a world can be read to its day cap.

`health` loads existing verified daily checkpoints from day 0 through the lesser of day 30 and the
observed horizon (seeds are assembled sequentially; a 1,000-player seed may retain several
gigabytes). An exact daily checkpoint takes precedence over a final world at the same minute,
because the checkpoint precedes terminal cleanup, which can void promises and close commitments
without moving the clock; the final world is the fallback when no exact checkpoint exists or an
early completed campaign supplies a later day. Health performs no replay, and a corrupt checkpoint
fails verification. Older runs without daily checkpoints or the passive records keep explicit
evidence gaps.

**The passive trace** (`tuning.bin`) has its own format version, checked frames and a final record
bound to the run's code, pack identities, seed and outcome hash. It captures every resolved
encounter (including those omitted from retained fight histories), learning, skill-slot resets,
authored skill losses with causal receipts, activity starts and ends and consumed effects; trace
format 2 also certifies passive service-use, sleep location, waiting and decision capture, and
legacy format 1 does not certify coverage. It adds no causal state; the external text client does
not write it and trace resume is not implemented.

`health` separates mechanical failures from behavioral review candidates: sustained rewarding
weak-monster farming, prolonged idle waiting, repeated action refusals, unusually large
instantaneous learning and early authored rank V. Evidence names actors, windows, fights, rewards,
group-adjusted danger and activity diversity; thresholds are report policy and change no simulation
rule. `requested_runs_complete` describes valid run coverage and `trace_evidence_complete` requires
captured evidence without mechanical failures; neither is balance acceptance, and a candidate is
not proof of an exploit. It also reports per seed the share of events with a recorded cause and a
second link (by kind) and the crowding of the warmth, trust and respect words. Per seed, `forecast` has
one row per class of proposal and per band of two hundred per mille of what the proposer expected of the one they
asked (`none` where they expected nothing; the last band takes 1000): `proposals`, `accepted`, `refused` and
`unanswered`, in integers, read from the `commitment-proposed` events and the promises. Only proposals put to
someone are counted (dues and tabs that run up unasked are not), those still waiting are in `proposals` only,
and rows with none are left out. A batch reads the same figures from `forecast.<class>.<band>.proposals` and
`.accepted` (`<band>` is `none`, `0-199`, `200-399`, `400-599`, `600-799` or `800-1000`), zero where nothing was
proposed.

**`worldlab matrix PLAN.json`** runs one baseline per seed plus named candidates ([example](../experiments/tuning-campaign.json);
the judging procedure is [TUNING.md §5](TUNING.md#5-run-experiments)). The strict manifest accepts `output`, `content`,
`battle_content`, `battle_text`, `players`, `floors`, `day_cap`, `overlays` (applied in order to the baseline and to every
candidate before its own), `seeds`, `jobs` and `variants` (defaults: `content` for all
three paths, 200 players, three floors, 180 days, one worker; `output`, unique nonempty `seeds` and a candidate are required).
A candidate has `name`, optional `overlays` and `disable` names and at most one scalar `changes`. Candidates compile before any
world starts; results keep manifest and seed order. Each variant saves ordinary run directories, batch metrics and `health.json`;
`matrix.json` holds identities, statuses, paired effects and coverage, per-seed `job.json` the execution, panic and invariant
failures. Failed jobs are excluded from paired effects and stay visible in completion coverage, and an incomplete matrix exits
with an error. Existing output directories are rejected; resume and memory budgets are not implemented; concurrent wall times
are unsuitable for performance acceptance.

## 1. The chronicle (Tier 2)

The chronicle is the always-on record of significant things that happened: compact, structured and
canonical. Prose is generated from it, never stored as truth.

An event (`ChronicleEvent`) has an id, a time, a kind, actors, a location, reasons, an optional
item, commitment, fact and second number, an `i32` value and the expedition it happened on. A
kind's schema (roles and typed fields, whether it is `caused` or `decided-by`, base significance,
consequences such as `deed` and `karma`) is a `chronicle "<kind>"` declaration in the world pack
(`content/rules/world/chronicle*.kdl` beside the rules that record it, and
`content/whimsy/chronicles.kdl`). Its words are a `sentence` in the telling pack
(`content/rules/telling/`), outside the world fingerprint ([STORY.md §4 and
§6](STORY.md#4-the-notation)). `World::record` checks every event against its schema.

More than four hundred kinds exist; `worldlab chronicle RUN --kind K` filters by one. A plain meal is no event; a
count of food, drink or a remedy is recorded only when it is better than a tavern serves or of a rare kind, and such
a lot (`lot-*` events) is then followed by the world.

**Significance.** A kind's authored `significance` and optional magnitude curve are its weight;
`a2_analysis::notability` reckons from it how much an event is worth telling
([STORY.md §6.2](STORY.md#62-notability)). It is recomputed for inspection, never affects decisions, and is what
`summary`, `notable`, biographies and the page's threads rank by.

**Kept fights.** A world keeps the fights worth keeping and every attempt on the boss. A kept fight
is the `Setup`, the choices made in it and the digest of its final state: resolving the setup again
under the run's battle pack reproduces the log and trace, which is how every reader gets them.
What is kept is in [BATTLE.md](BATTLE.md#kept-fights); the boss attempt in
[Floor 1](floors/01-town-of-beginnings.md#the-boss-attempt). Kept fights carry explicit chronicle
event IDs (not array offsets), boss-attempt events among them.

**Propagation records.** For tracked facts ([knowledge-and-social.md
§4](knowledge-and-social.md#propagation-tracking)) a separate stream beside the chronicle holds
`(time, learner, fact key, value, confidence, source, hops)`. Each record is 32 B in memory;
`World.propagation` seals complete groups of 4,096 into compressed chunks while its serialized
sequence stays byte-compatible with the earlier flat record vector. The memory gate counts this
compressed backing and the pending records.

`CommitmentHistory.commitments` is a `CommitmentStore`: it seals complete terminal pages of 256
records while keeping the newest 64 records mutable. Ordered readers preserve dense IDs, and the
flat sequence serialization remains byte-compatible with the former `Vec<Commitment>` field.
The memory gate counts compressed page backing and the details of live records.

## 2. Commands

`worldlab --help` lists every command and flag (`-h` also works after a command, and
the `policy-*` commands answer it too; an unknown command or option is a usage error and exits 2).

- Simulate: `run` (prints the final world hash), `world` (save the run, optionally render it), `probe`
  (campaign smoke), `exercise` (campaign counters and budgets), `batch` (progression screen by default, see §6), `play` (the text client; `--json` prints
  the observation as the protocol carries it, [protocol.md §8](protocol.md#8-the-text-client-worldlab-play)).
- Releases: `experiment freeze|run|report` (above).
- Read a run: `history`, `keep-decisions` (§9), `verify`, `summary`, `stuck`, `weekly` (§10),
  `guilds`, `bio`, `sample`, `prose`, `motive`, `notable`, `episodes`, `player`, `chronicle`,
  `item`, `fact`, `incident`, `packet`, `rel`, `stories`, `why`, `trace`.
- Read a batch: `health`, `trait-value`, `cast`. Compare: `compare`, `ablate`, `sweep`, `matrix`,
  `bench`; `audit-memory` with the `memory-audit` feature (§8).

The default `authoring` feature compiles content from source. The compiler-free consumer build
(without it) rejects source options, `--telling`, `--story`, `exercise`, `probe`, `ablate`,
`sweep`, `matrix` and `bench`; `run`, `world`, `batch` and `play` then need `--release`.

**Run options** (`run`, `world`, `batch`, `exercise`, `probe`, `ablate`, `sweep`, `play`): `--seed`
(default 1); `--release PATH` (`run`, `world`, `batch` and `play` only: a compiled immutable release, which conflicts
with every source option);
`--content`, `--battle-content` and `--battle-text` (the content tree, battle rules and narration
directories; all default to `content`); `--players`; `--floors` (highest built floor to run to,
default the highest in the pack); `--overlay` (repeatable; [content-cardinal.md
§8](content-cardinal.md#8-overlays-ab-experiments)); `--day-cap` (default 365); `-o`/`--output`.
`--profile NAME` names the settings of a run, prints them on stderr and keeps the name with a saved one:

| Profile | What it is | For |
|---|---|---|
| `production` | The pack as shipped, which settles a routine day in one step (`settle-full-every 480`) | The world the game runs |
| `reference` | The shipped pack under `experiments/reference-profile.kdl` (`settle-full-every 0`): every decision made in full | Judging a candidate or a cheaper profile |
| `selective` | The shipped pack under `experiments/selective-profile.kdl` (`settle-full-every 1441`): as `accelerated`, but nobody who fights for a living, is within six levels of the next boss's ask or is in company with either is ever settled | Meant for who comes up behind the front; [on trial](../experiments/trust/README.md#climbers-the-selective-profile), trusted for nothing yet |
| `accelerated` | The shipped pack under `experiments/accelerated-profile.kdl` (`settle-full-every 1440`): a routine day decided once a day, mail answered without thinking the day over, and a town behind the front living one day in four in full and keeping its promises by rule on the others | Ranking candidates on grown worlds by floor clears, deaths, levels and money held, where it passed the [trust rule](../experiments/trust/README.md#after-the-pause-between-gates) on the present engine. Career changes on young ones. Not friendships, promises kept or raid turnout, and no figure of its own |
| `exercise` | Overlay, floors and day cap from `experiments/exercise-profile.kdl`; an explicit `--floors` or `--day-cap` wins | The campaign's timing budgets |

A profile is what its pack says, so a checkpoint, a save and a replay carry theirs in the pack
fingerprint. The world hash covers that fingerprint, and the fingerprint covers the path and
bytes of every overlay: compare hashes only between runs given the same overlay files. `run` and `play`
save a run directory only when given `-o`; `world`, `batch`, `exercise`, `probe`, `ablate` and
`sweep` require it, and the output directory must not exist. The battle pack must cover the world
pack. An observer-pattern overlay (`pack "story"`) goes to the story compiler and out of the world
fingerprint. `world --progress` prints each completed day to stderr; the default `world` saves the run and prints its directory.
With `presentation`, `world` also renders the page and prints its path unless
`--no-history` is set. `history RUN` can render a saved run later.

`make run`, `make probe` and `make exercise` share the authored exercise profile: three built
floors, `experiments/exercise.kdl`, 180 days for an exercise and 60 for a probe. `probe` and
`exercise` run the profile's seeds (1, 2, 42); `exercise` reads its counter table, compares its
measurements with the budget rows and writes `exercise.json`, and a counter failure or a row past
its stop line fails the command. `exercise` refuses a build other than `iteration`, `--players`,
caps or floors other than the profile's, and a pack population other than 200. `make run` runs
`world --profile exercise --no-history` for `DAYS` (default 90) at `SEED` (default 1), and saves
the run without generating HTML. `PLAYERS=1000` overrides
the population (default from `content/rules/world/population.kdl`), `FLOORS=1` stops at the first
floor, `RELEASE=dir` runs a compiled release instead of source.

**Arguments.** A player is an id or a unique name. `item` and `why` take numeric ids. `fact <kind>
<a> [--b N]` takes a fact-kind name and its first argument (an id, or a location name). A time is
`dN`, calendar midnight at the start of day N (the world starts at 18:00 on day 0), or a number of
minutes. Readers read a run from disk and do not simulate; `player --at`, `trace` and `why --deep`
replay and refuse a window the executable cannot reproduce to the stored hash.

### A run directory

`meta.json` holds `format` (`RUN_FORMAT`, **32**; unknown fields are refused), seed, content and
battle fingerprints, code identity, players, day cap, end reason, final hash, elapsed time, optional
profile, the `release` binding and `floors`: each floor completed, in the order they fell, with
number, boss, the minute and day the boss fell, the hash of the world stored for that minute and
`checkpoint`, the digest of the checkpoint that stores it. Loading checks a floor's checkpoint
against that digest rather than hashing the floor's world again.

- `release/`: the immutable artifact (manifest, build recipe, effective calibration, six packs;
  [RELEASE-WORLDLAB.md](RELEASE-WORLDLAB.md)).
- `snapshots/`: `d000.bin` (the initial complete world), retained daily `dNNN.bin` boundaries,
  `final.bin`, and `floor-NN.bin` for each completed floor.
- `inputs.log` (external players' turns; empty for an all-heuristic run), `chronicle.bin`,
  `fights.bin`, `propagation.bin`, `story-log.bin` (derived typed matches), `observations.json`
  (every story match, repeats flagged), `peak-state-bytes.txt`, `weekly.bin` (§10) and `tuning.bin`
  (written by every simulating command but `play`).
- Derived by readers and safe to delete: `decisions.bin` (from `keep-decisions`), `history.html`,
  `economy-days.bin`, `decisions-replayed.bin` (§9), `health.json`, `memory-audit.json`;
  `program.txt` is the relative pointer `make run` writes to the executable it cached once in
  `runs/programs/<code digest>`.

Packs and snapshots are postcard behind a format header; `inputs.log` is length-prefixed postcard
frames. Daily, final and floor checkpoints use an `A2C2` envelope: the world without its chronicle
and propagation records, with each history's prefix length and digest and a digest of the body;
loading combines their state with those prefixes of the shared `chronicle.bin` (the lossless `A2CH`
dictionary encoding, compressed in version 4; DEFLATE version 3 and uncompressed version 2 remain
readable) and `propagation.bin`,
refusing a prefix whose digest differs, then validates
the invariants ([architecture.md](architecture.md) §10). A checkpoint in the retired `A2CP` layout is
refused by name. A
floor is completed when the pack's boss for it is recorded cleared; its snapshot is the world at the
end of the minute the boss fell, written when the run is saved by replaying from the last retained
boundary before that minute with the logged turns (a run saved inside that minute lists the floor at
its next save).

**What loads.** Formats are listed in [STRUCTURE.md §4](STRUCTURE.md#4-the-contracts) (currently
`SAVE_FORMAT` 86, `PACK_FORMAT` 93, `PROTOCOL_VERSION` 46, `STORY_FORMAT` 9, `TELLING_FORMAT` 5, `NARRATION_FORMAT` 16). A
directory with another `RUN_FORMAT` is refused: `run format N, expected 32; use the preserved
executable that recorded this run`. The release manifest records each pack's format, and a pack whose
recorded format differs from the executable's is refused before any pack is decoded, naming the file
and both numbers (a run saved under telling format 4 fails with `telling.pack format 4, expected 5`).
Such a run is read with the `worldlab` that wrote it; no command converts it. A directory is also
refused when its packs, final snapshot, hash and input log disagree, a listed floor's snapshot is
missing or not at the listed minute and hash or not the world at that floor's completion or holds
inputs the run does not, the final world has completed an unlisted floor, or the weekly series is
missing or damaged. A run that merely predates a template the report calls by name still loads and
is told again with `--telling content`. `--telling DIR` is taken by `history`, `prose`, `bio`,
`sample`, `chronicle`, `episodes`, `why` and `motive`; `--story DIR` by `history`, `prose`, `bio`,
`sample`, `episodes` and `stories` (which also takes `--overlay`); they tell the saved run in the
words and patterns a tree holds now without simulating. `meta.code` is the digest of the writing
executable; read-only inspection does not need engine equality, while replay, `verify` and regenerated
choice traces need matching engine semantics and reproduce the stored hashes.

### `summary` and `stuck`

`summary` prints the seed, end reason, day and final hash; for each floor the day and minute its
boss fell or that it was not cleared; every metric as JSON (§6, unmeasurable ones listed; batch-only
timing, allocation and narration keys absent); the top five smiths by successful upgrades and top
five brokers by facts and guides sold; the raids and sign-ups; each storylet's matches; and the 15
most notable events.

`stuck RUN [--at DAY]` reads the final saved state by default. It picks the first boss still standing in the front's order
(a field boss that bars the labyrinth counts; with every frontier boss fallen it says so) and prints the first shortfall
and counts at every stage: living people, those on the floor, at the boss's requested level, holding the clear-boss goal,
calls, signers and met attendance on the latest call, companies mustered, people at the boss place, attempts and wins; also
level-ready people without an activity, obligation or raid, those who know a usable subjective route to the boss, and the
injured. These present-state checks are planning guidance, not a claim that a resolver rejected anyone. The last call shows
its window, each signer's retained obligation outcome and present state, the muster and the company's retained leader. The
boss's gate tallies follow with evaluated and passed counts and every recorded refusal reason, accumulated only up to the
state inspected; denominators count evaluations of that gate, not unique people, and aggregate reasons cannot say which
candidate got which refusal. The diagnosis reads saved data and runs the same subjective route query agents use, without
stepping the simulation.

`stuck --at DAY` takes a saved-day suffix, restores exactly `snapshots/dNNN.bin` and never replays:
`--at 0` is the initial state, `--at 7` minute 10,080 (18:00, not the midnight `d7` means elsewhere).
It prints the actual calendar day, clock and minute. New saved runs keep exact daily boundaries,
older ones may keep only weekly ones. A missing boundary, a day beyond the recorded end or a
snapshot with the wrong time, seed, population or input prefix is an error; no other stored moment is
substituted.

### `bio` and `sample`

A biography is what a person's days went on and the noticeable turning points of the life. A sparse
life stays sparse. `BiographyIndex` indexes player events once per run and takes the story program's
recognised lines and the lines read from kept fights as candidates beside its own. For each person
it exposes an opening sentence, the chosen lines (text, time bounds, evidence IDs, whether told from
the person's own totals), the chapters, a closing for the living and a separate nerve list
([STORY.md §6.4](STORY.md#64-the-tellers)). All wording is telling-pack templates
(`content/rules/telling/biographies*.kdl` and `biography-*` templates beside other rules). The
choice (`crates/analysis/src/biography.rs`, `highlights.rs`; weights in `calibration::highlights`):

- **Score.** Each candidate scores surprise (its notability), stakes (what the kind puts at stake),
  specificity (distinct things named beyond who and where, capped) and emotion (a recorded break,
  hold, grief or heartening), less a discount for each earlier life told the same kind of line about
  the same object. Bookkeeping lines (home, household, drink, table) carry a penalty and are told
  only where nothing else is. A line that restates a wider line's events without telling more is
  dropped. No single routine event is a line (a hunt, a purchase, a conversation, an initial career,
  level progression); several events of one kind in one life are one counted line (`many`).
- **What must be told.** A death, a wedding and its end, a mourning, a break of nerve, and anything
  that put a life, a limb or a home at stake and was notable in its world are told one by one,
  heaviest stakes first, at most four; other stake-bearing events not told one by one are counted
  in one line.
- **The rest.** The highest scores that reach the floor (900), one to a family, up to five
  highlights in all. A life with nothing above the floor is told plainly; nothing fills space.
- **A working life.** Routine is told once as a line of counts: the field, the town, a trade at the
  water or the bench, their word, where they slept, a free hour, drink. The most telling frame true
  of the person is chosen, discounted where earlier lives were told the same frame about the same
  place. Counts come from the chronicle and each person's tallies; nothing is re-simulated.
- **Shape.** A line resting on the one before it (an event caused directly by one of the earlier
  line's) is told with it as one sentence (`life-because`). Lines are cut into at most five chapters,
  each opening on a turn (a career or nerve line, a book read, a grief) and holding at least two lines.
  A milestone uses its exact date. Causal language needs an explicit event link or stable commitment
  reference; a personal retreat claim needs the participants alive at that event; surviving a shared
  clear does not imply taking part in defeating the boss.

`--why` adds the supporting event IDs. No line prints a share or level as a figure: the figures a
biography gives are col, counts and days. `bio` prints the name and id, the careers in order and
whether they survived or the day they died, then the opening and lines (`Day N · …` or `Days N–M · …`):

```
Haru (17) — hunter → smith; died day 41
...
Days 2–6 · Kept returning to the hunt with Mei and Taro.
Day 9 · Refused a proposal from Ren, who had broken their word to them on day 4.
Day 41 · Died in Boss Room.
```

`sample` prints `--alive` living and `--dead` fallen players (five each by default), drawn with a
stream seeded from the run's seed, so a run gives the same sample every time.

### `prose`

`prose <run> [--packet] [--no-render] [--no-decisions] [--json] [--dump DIR] [--telling DIR]
[--story DIR]` measures how the history page reads. It reads back the finished markup of every
surface of every tab (each chapter, panel and library sheet) as lines, holds them to lints, counts
what they repeat and checks their claims against the chronicle. What the page is built from (life
lines, tie rows, outings) is measured beside it, and the Rust sentence frames of the report are
rendered at several counts from its source. A gate cannot be met by changing how the page is drawn.
Output is tables by tab and surface, the first three examples behind every lint, and a summary of
every measure with its value per tab, target and PASS, FAIL or WATCH; a failing gated measure
carries a `[fixed by …]` tag. The exit status is non-zero while a gated measure fails; WATCH
measures never block. `--json` prints the same as one document for diffing. `--no-render` measures
only the underlying structures (the quick form). `--dump DIR` writes every surface as plain text
under `DIR/<tab>/<surface>/`. The render uses a stand-in directory of links in the system temporary
directory (the economy keeps daily reductions beside the run) and writes nothing into the run's own.
Decisions are replayed as `history` does unless `--no-decisions`. `--packet` prints instead a
reading packet for judging by eye: every chapter of the last tab, the notable outings, ten lives
(five by rank, five drawn with a seed from the run) and every death.

The surfaces are the tabs (`world` and each floor) with their chapters and panels, plus the one `library` every tab opens
into, with every sheet by kind. Thresholds are constants in `report/prose/`; the gated families (zero unless a bound is given):

| Family | Held |
|---|---|
| Vague referents, machine tokens | no `something`, bare `a promise`, `an item`, `a member`, `a guild` and the like; no kebab-case ids, `name(args)`, `(7)` after a noun, `commitment 42`, signed numbers, `of 100`, a belief with no value, stray punctuation |
| Grammar | no known grammar defect in rendered or chronicle sentences, `1 meetings`, `Levels 1–1`, five digits with no commas; Rust frames right at 0, 1, 2 and many; no developer notes shown |
| Life stories | dated lines saying a quantity in a word or counting with a figure at most 25%; mean life story at most 600 characters; every life told; a spread of sentence shapes; every told sentence has evidence; no storylet matching in over a tenth of lives |
| Repetition | chapter lines on a day an earlier line already told at most 10%; sections telling one death at most 2; no chip repeating a target in a section or restating its line; links repeating a target in a card at most 5%; no fact row restating the opening line |
| Tooltips, library | none reading "Reasons" or equal to their label; no sheet whose body is its tooltip; no tooltip leading to another or itself; one stored body per sheet key |
| Truth | a stage line's clock, a chapter title's person and "It happened N times" agree with the chronicle; "stood beside", "company", "stood over", "found their nerve again" only where true; mourners counted the same by Monument, death sheet and tab (longest roster 4 names then "N others"); chapter titles unique in a tab |
| Outings, ties, recall | one verdict at most 60% of told outings, one beat at most 40%; outing, tie and company sentences naming something beyond who and where at least 80%; every outing told with a verdict and once; no tie row cut off; events in each person's top 3% by notability with stakes of 500 or more told at least 95%; every wedding told |
| Why digests | none built from a plan an event only inherited; none over four sentences, 75 words or 28 words a sentence; every felt clause rests on its person's own event |

Watch measures never block: lines telling one death, mirrored pairs, same-shape neighbours, sheets told differently by tabs,
entries stored as a tooltip alone or folded, lives with no line resting on an event with something at stake, and the
share of highlights told with a felt clause. A defect found by reading becomes a lint (`report/prose/lint.rs`, or `PATTERNS`
in `report/prose/mod.rs`) with the sentence that showed it and a near miss that must stay clean.

### `notable`, `episodes`, `motive` and the other readers

- `notable <run> [--top N] [--explain EVENT]`: the N (default 25) most notable events with the parts
  of each score ([STORY.md §6.2](STORY.md#62-notability)); `--explain` prints one event's line,
  rank, parts and a line for each direct cause. Lives, why views and the page's threads, front page,
  people and gazette read the same reckoning.
- `episodes <run> [--top N] [--telling DIR] [--story DIR]`: the grouping every page surface reads:
  cause coverage by kind, what each bridging edge was needed for, the largest scenes and best
  stories, every death's counts ([STORY.md §6.4](STORY.md#64-the-tellers)).
- `motive <run> --frame NAME [--top N] [--all] [--per-kind] [--no-decisions]`: the why digests of the
  most notable events of one frame with where each sentence came from (`--all` reads every event,
  `--per-kind` takes the most notable of each kind first); frames in [agents.md
  §12](agents.md#12-reason-codes).
- `chronicle`: one rendered line per event, filtered by `--kind`, `--actor`, `--from`, `--to`. A line
  names the event's reasons (a consideration or trait by name, `belief <kind>(a,b)`, `memory of
  <name>`, `commitment N`, `event N`) and never what each weighed; `summary`, `item`, `rel` and the
  client's `journal` render events the same way.
- `stories <run>`: one JSON object per story match (storylet, cast, completing event, evidence,
  repeat, text); filter by `--storylet` and `--actor`. `--story DIR [--overlay FILE]...` recognises
  the run again with another tree's patterns; `stories <run> why-not <STORYLET> [--bind
  VAR=PLAYER]...` says where each trigger event's binding stopped; `--cards` and `--cut` show the
  cards and what reached a surface ([STORY.md §5](STORY.md#5-the-runtime-and-its-tools)).
- `rel <run> <a> <b>`: each direction's relationship (affinity, trust, respect, familiarity, the four reliabilities, routine
  promises kept and broken, fights on the same side, last contact, known occupation, memory ring), the incidents the one
  holds that the other did or had done to them (one line each: kind, doer, target, day, source, hops, confidence,
  status), and every event both took part in.
- `incident <run> <kind> <doer> [--target PLAYER] [--day N] [--holder PLAYER]`: everyone who holds an act of that kind laid
  to that doer, each followed back teller by teller through the tellers' own stores to where the word began. The last line
  of each is `root:`: someone who `was there` (took part or saw); `written in item #N` or `posted at <town>`; a teller who
  `named another doer (lie, event #N)`, with whom that teller really holds the act of; or `lost at <person>, who no longer
  holds it`. A lie is recognised from the record and not from the truth: the holder at the end of the chain has the
  incident from a teller who stands as its root and does not hold it, and their `incident-learned` cites a conversation
  that cites a `lie` by that teller. A conversation that carried both a false fact and a true incident its teller later let
  go would read the same way.
- `player <run> <player> [--at TIME]` prints the person's whole saved state as JSON, at the end or replayed to `TIME`, their incident store included
  (`incidents.held`, with the event each was learned at beside it in `incidents.learned_events`), and then, under
  `impressions held:`, one line for each impression they hold (`<impression> of <person>: <what it says>`) followed by
  an indented `rests on` line for each supporting incident, newest first, in the form `incident` and `rel` use. A
  supporting incident the holder has since let go is named by kind, doer and day with `no longer held`. Nothing is
  printed after the state when they hold none, which is the case for every person in a run with `impression-limit 0`.
- `guilds <run>`: each persistent company's founding, joins, departures with reasons, dues, policy changes and purse and
  store movements (`a2_analysis::guilds::histories`, typed receipts only; the acts are in [GUILDS.md](GUILDS.md)).
- `trait-value <batch> [--json]`: for each trait and level, holders against everyone else across a batch's runs (alive,
  level reached, col held, standing) with 95% bootstrap intervals and a verdict against the trait's price (liability,
  advantage, as priced, within noise, too few to judge), then by thirds of each temperament axis. The runs must share one
  content fingerprint.
- `cast <batch>`: what became of each authored cast member in every world (death and cause, level, career, weapon, closest
  tie, what they were known for), then one line per person.

### `packet`

`packet <run> --rule <RULE> -o <DIR> [--other <RUN2>] [--top N] [--lives ID,ID,ID]` writes reading packets: for
each event the rule chooses (`--top`, default 10), one plain-text file in `DIR` that a reader who has not seen the
simulation can answer from. `DIR` must be absent or empty. A file holds a header (the rule and its ordering, the
run's seed and content fingerprint, the event's ID, minute and notability, so the item can be found again), the
event, the reasons recorded on it with the learning event behind each cited belief and each impression's
supporting act, the direct causes with their roles (`why --roles`), what each person involved held at the event's
minute (their impressions of the others involved and the acts those rest on, the acts they hold of or to those
people, the beliefs the reasons cite, their tie to each other; the run is replayed to that minute as `player --at`
does, and fails as it does when this executable does not reproduce the run), the same day's other events of the
first person, and what followed: the next events of the persons involved within 7 days, at most 12.

| Rule | Chooses |
|---|---|
| `refusals-naming-impression` | `commitment-refused` events with a reason that names an impression held against the proposer (weight below zero); an impression in their favour does not count |
| `refusals-naming-answer` | `commitment-proposed` events with a reason that names an expected answer and whose commitment was then refused, each shown with the refusal that followed |
| `warnings-told` | `storylet-offer` events of `warn-a-friend` |

Each rule orders by notability, highest first, and ends ties in ascending event ID. `--other` writes beside each
item `<item>.other.txt`: in the other run, the lowest-ID event of the same kind by the same first person on the
same day (and the same packet for it), or, when there is none, that person's events that day there. `--lives`
writes `life-<ID>.txt` for each player, the dull case: biography, the last 365 days of the person's chronicle
(to death or the end of the run; the most recent 200 events, with a line saying how many earlier ones are not shown), and everything they held at the end. Files are named
`<rule>-<rank>-event-<ID>.txt`. The same run and arguments give the same bytes.

The experiment plan `experiments/deep-sim/matrix.json` runs the shipped pack, `off` and each single-capability-off
overlay: `no-incidents`, `no-incident-talk`, `no-impressions`, `no-roster`, `no-presumed`, `no-expected-answer`,
and `no-briefing`, which sets `pooled-muster-briefing 1` (the earlier muster, so the comparison is a briefing by
telling against pooling, not against none). `no-roster.kdl` does not load on a pack without `withhold-roster`.

Fights have their own bench, `battlelab` (`cargo run -q -p a2-battlelab -- --help`); see
[BATTLE.md §10](BATTLE.md#10-how-it-is-checked) and [BATTLE.md#historical-battle-qualification](BATTLE.md#historical-battle-qualification).

## 3. `why`

`why <run> <event-id> [--deep] [--roles] [--effects] [--max-hops N] [--max-nodes N] [--telling DIR]`
walks the event's causal chain (the event, then the earlier events its reasons reference). For each
it prints the rendered line (day, id, text with its reasons by name, kind), the reasons as JSON with
the weight of each, and for a belief reason its propagation per actor. `--deep` also runs the trace
of §4 for the event's first actor over the day before the event.

The walk is bounded when asked. `--max-hops N` follows at most N links from the event and
`--max-nodes N` holds at most N events, the event itself among them (at least 1). The walk goes a
link at a time, so a limit leaves out what is furthest from the event; where one link reaches more
than there is room for, the earliest are kept. After the chain a line says whether that was all of
it: `causes: complete`, or `causes: truncated at N` for a walk that stopped at a limit holding N
events. With neither option the whole chain is walked and the line reads `complete`.

`--roles` adds under each event one line per direct cause, `because #ID (role) [kind]`. The role is
read from the kinds of the two events ([STORY.md §3.2](STORY.md#32-cause-is-a-recorded-relation)):
`plan` (the adoption of the plan the event's decider was carrying out), `promise` (an event that
carries a promise the event names), `learned` (a `fact-learned` or an `incident-learned`), `recorded` (anything else the
resolver named). `--effects` then walks the other way under the same limits, printing what came of
the event (its line, and its roles when asked), and ends with `effects: complete` or
`effects: truncated at N`.

```
d0 #100    Sora Sasaki made an offer at Town of Beginnings (belief location-exists(0,0), belief zone-danger(0,0), timid). [storylet-offer]
```

## 4. `trace`

`trace <run> --player P --from T --to T` replays a window with tracing on and prints one JSON record
per decision: `time`, `player`, `scoring`, the `turn` and the resolver `report`. For a heuristic
player `scoring` holds the candidate careers and methods (goal, utility, whether allowed, every
consideration term with its weight), proposals answered, obligations (keep against the alternative)
and the retention decision (current utility, best alternative, inertia margin, protection, kept or
not). For an external player it is the logged turn with `controller` `"external"`, the sequence and
attempt, and `scoring` `null`. The window must end within the run, and replaying from the nearest
snapshot must reproduce the stored hash or the command refuses. This is the main debugging tool for
cognition.

## 5. Provenance and propagation

- `item <run> <id>`: an item's record (kind, owner, plus, durability, when and by whom made and its
  grade, owners in order, upgrades, kills, facts, author, last mending, what it was won from) and each
  chronicle event that names it. The history page tells the same as a story (§9).
- `fact <run> <kind> <a> [--b N]`: every propagation record of one fact (time, learner, value,
  confidence, source, hops) in order: the spread from the first observation, each hop's channel, and
  where wrong values entered and were corrected.

## 6. Batch experiments

Use a new output directory for each batch. Every mode checks invariants and writes
`metrics.json` and `metrics.csv`. Select at most one mode.

Each seed reports metric extraction time in microseconds on stderr. It includes
story recognition and fight recollection when enabled. It excludes simulation,
waiting for a measurement slot, final hashing, invariant checks and output.

| Mode | Measurements | Saved worlds |
|---|---|---|
| `--progression-screen` (default) | Progression subset, no story or narration evaluation | None |
| `--screen` | Full metrics including stories and narration | None |
| `--metrics-only` | Full metrics without review or evaluation replays | One run per seed with daily snapshots |
| `--save-runs` | Full metrics, biographies, grades, qualitative review and evaluation (§8) | One run per seed with daily snapshots |

Older commands that read `s<seed>/` or `evaluation.json` from a bare batch must now
request `--save-runs`. For inspection alone, rerun the seed with `--metrics-only`.
Full screen metrics match saved metrics apart from timing and observer allocation costs.

`--seeds` is a range `A..B` (inclusive, ascending, at most
10,001) or a comma list without repeats; the default `1..3` suits diagnostic comparisons (one seed
smoke-tests a merge, three do not establish clearing reliability; see [TUNING.md](TUNING.md)).

Use `worldlab batch --progression-screen --seeds 42 --players 12 --day-cap 4 -o batches/first`
for a small native progression check. It keeps the sealed history, daily and
final invariant checks and final world hash. It reports players, day, deaths,
decision count, current careers, clear days, funnel counts and rates, and
instrumentation size. The request records `metrics` as `progression` or `full`.
A progression row carries `screen.progression=1`. Its empty pattern list means
story recognition was skipped. Families outside the subset are unmeasured,
including fight narration. Missing clear days and undefined rates appear in
`metrics.unavailable`. Use `--screen` for the full metric set or a saved
batch for story evidence, replay and review.

Before any screen worker starts, `request.json` freezes the ordered decimal-string seeds,
release ID (including packs and build inputs), executable digest, day cap, chronicle window,
requested `A2_WORKERS` and exercise profile digest if present. Format 2 uses the release experiment
identity algorithm with the domain `aincrad2-screen-v1\0` over `resolved`.

Each worker publishes `seed-<seed>.json` once. To inspect an interrupted screen, start from
`resolved.seeds`. Match each record's `request` to the request digest and its seed to the
requested slot. A `valid` outcome carries a row with the same decimal-string seed and no
invariant error. An `invalid` outcome records an invariant violation and an `error` records
an execution failure. Both carry a reason and fail the command. Missing records are
unfinished. Ignore `.tmp` files. A fresh invocation requires a new output directory.

`complete.json` confirms all requested measurements validated before aggregate publication.
Each file appears by atomic rename, so interruption can leave complete measurements without
one or both aggregate files. Successful aggregates retain the usual numeric seeds and
requested order. This protects against process interruption. Host power loss and automatic
resume are outside the contract.

`run`, `world` and `batch` seal the chronicle while they simulate: every two days, events older than two days of the
kinds that happen more often than once in a hundred days for each person are compressed into sealed segments and
leave the resident log, unless the world's state still names them. Nothing is lost: the hash, snapshots, checkpoint
digests and the saved history read the sealed events back, and a sealed run's final hash equals a whole one's. A full-metrics batch
reads sealed segments to measure its metrics and recognise its stories; `world` and `run` leave
the stories to `history`, which recognises them on load and keeps `story-log.bin` and `observations.json` bound to its
build and the run's final hash.

`compare A B` needs two batches with the same seeds. For every metric measurable in both it prints
the median in A and B, the paired median difference (seed k against seed k; keyed RNG streams make
that meaningful), a 95% bootstrap interval (1,000 resamples, fixed stream, exact for
constant differences), a noise verdict and pair coverage. A missing metric stays missing, except
supported sparse instrumentation counts: the row must have `funnel.schema_version=1`,
`funnel.boss_count` and positive `instrumentation.state_bytes`, the key must name an actual `Stage`
and `Reason` with explicit global attempts and passes, and a boss ID must be within that row's pack;
such an omitted count is measured zero. Explicitly unavailable metrics, missing rates and legacy
data without metadata stay unavailable. Rates come first, then final outcomes and other metrics.
Unlike `ablate` and `sweep`, `compare` keeps timing metrics.

The pair count is metric-specific. Clear times include only seeds that cleared on both sides;
report per-arm clear/non-clear counts against the requested seeds, as required by [TUNING](TUNING.md#6-compare-and-verify).
With fewer than three pairs or a zero-width interval, the verdict is
inconclusive. Otherwise it reports whether the interval excludes zero.
With no common observations, only coverage and the inconclusive verdict remain.

### Trials

A trial is one change against the unchanged world on fresh seeds, judged by a rule written before its first world: the form of the questions in [experiments/opening](../experiments/opening/README.md).
`experiments/opening/question-24.json` is one. It names the profile, people, floors and days, the seeds by use, the measures with what each reads from the world on its last day, and the rule.

- `trial begin TRIAL.json OUT --arm unchanged=DIR --arm CHANGE=DIR` freezes it: the trial, both releases (built from a pack, or a compiled release taken as it is) and the program. It refuses arms of two engines, arms that are the same release and a release of
  another population or profile. `--program FILE` freezes another build than this one.
- `trial run OUT` runs the worlds that are due, one at a time, both arms of a seed after one another. After a stop it goes on: the world that was stopped starts over, unless it finished alone. One that ended in error ends the call; the next goes on past it, and only `--again` tries it once more. `OUT/worlds/ARM-SEED.receipt.json` keeps every try
  with its CPU time, wall time and peak memory, each by itself. What was not measured is `null`, and a try whose runner was killed is marked `at_least` and shown with a `>`. (CPU time and memory are read on Linux only.) Of a finished world every thirtieth day and the last are kept.
- `trial judge OUT` reads each world, after checking that it is the frozen release, engine, program, seed and days, that it reached its last day and that this is the world it ended with. It prints a line a world and a line a clause and writes `verdict.tsv`, `judgment.json` and
  `experiment.json`, simlib's record of the same worlds. A clause that needs a world that failed, was stopped or is missing is undecided, and the command exits 3.

The rule alone decides. simlib's paired estimates stand in its record beside it, where a CPU time nobody measured reads 0, as simlib has no word for it. When every clause is a `between`, as when the unchanged worlds were run elsewhere, only the changed arm is frozen and run, and there is no `experiment.json`. A bound is `at-most-share` (thousandths of the unchanged worlds'), `at-least-more` or `between`, `over` the `sum`, the `mean` or `each`.
Measures read `{"deaths": [FROM, TO]}`, `"floors"`, `"ready"` (people at the level the next lord asks) and `{"floor-day": N}`. A floor that never fell is outside every bound and is not a missing world.

### Trust in a cheaper profile

`trust begin STUDY.json OUT` freezes a trust corpus: the study, the engine's source identity, the program, the pack and both profiles. It refuses an `OUT` begun by any other. `scripts/trust.sh` and `scripts/trust-late.sh` with
`--study` call it, run the worlds into `OUT/worlds.tsv` (profile, arm, seed, the measures in order, microseconds) and call `trust judge OUT`, which prints the table and verdicts and writes `verdict.tsv`, `judgment.json` (missing and
undeclared worlds, rank agreement, error in size, coverage, certificate or the reasons against one). `trust audit OUT MEASURE` counts [what the cheaper profile drops by mistake](../experiments/trust/README.md#what-the-cheaper-profile-drops) and writes `audit-MEASURE.json`. `trust ask` answers whether a question may go to the cheaper
profile, and exits 3 when it must go to the reference. The rule and the meaning of a certificate are [the corpus'](../experiments/trust/README.md#certificates).

### Ablations and scalar sweeps

`ablate --seeds 1,2,42 --day-cap 200 -o experiments/off` runs a whole-pack baseline and seven paired
variants, each disabling one subsystem:

| Variant | Content transformation |
|---|---|
| `eating` | Remove the fare rules (the existing no-fare behavior). |
| `leisure` | Reset leisure rules; remove pastimes, tastes, lifestyles and their enjoyment modifiers from retained traits and conditions. |
| `medicine` | Reset medicine rules to their disabled defaults. |
| `shelf` | Remove remedies and reset apothecary rules. |
| `styles` | Remove fighting-style definitions. |
| `cast` | Disable authored population members, keeping seeded generation. |
| `gossip` | Set `gossip-facts` to 0, so no news is passed on automatically. |

`--only eating,medicine` selects a subset; `--only none` runs one neutral variant, which keeps the
baseline's pack fingerprint, final hashes and semantic metrics. Timing is excluded from effects. All
variants refresh and validate runtime data, check battle mirrors and stop on a run invariant failure.

`sweep NAME=A..B[:STEP] --seeds 1,2,42 --day-cap 200 -o experiments/number` runs one baseline and each
scalar point. `NAME` is a generated selector (`declaration["name"].property.arg[i]`, see [TUNING.md
§5](TUNING.md#5-run-experiments)) or an unambiguous scalar field name; array cells need the full
selector. Endpoints and steps are signed integers (the omitted step is `1` ascending or `-1`
descending; it must be nonzero and point toward the endpoint); the grid holds at most 10,001 points
and includes the endpoint only if the step lands on it. Sweeping population count together with
`--players` is an error. Each point freezes the active source tree and overlays in order and compiles
the exact scalar change through Cardinal (a validated overlay when its semantics match, otherwise a
frozen source replacement; originals and locks untouched; a masking overlay is unsupported, never
silently overriding). Invalid points are recorded individually; setup and IO failures stop the command.

Both use the deterministic parallel seed runner of `batch` and keep `whole/metrics.json`,
`metrics.csv` and saved seed runs per variant; sweeps add `parameter.json` and frozen sources under
`variants/point-NNNN`. `experiment.json` (format 1) records code and pack fingerprints, seeds, day
cap, population, trial status, differences, intervals and sensitivity estimates; neither writes the
full batch evaluation. Effect rows report the paired seed count and the 95% median bootstrap
interval; a rate with a zero denominator stays undefined. A pilot seed estimate scales the observed
half-width by the square root of the pair count toward ten percentage points for rates (or a tenth of
a nonzero final-outcome baseline); it assumes exchangeable seeds and stable noise, is not a power
calculation, and fewer than three pairs, a zero-width pilot or an unavailable baseline is
inconclusive.

### Standard metrics

Keys in `metrics.csv` (`summary` prints all but the batch-only cost and narration keys). A metric a
run cannot measure (no clear, no raids) is listed under `unavailable`, never given a zero.

| Group | Metrics |
|---|---|
| Outcome | `clear_day` (first built floor's; absent without a clear), `clear_day.floor<N>`, `floors_cleared`, `deaths`, `deaths.cause.*`, `.zone.*`, `.day`, `failed_boss_attempts`(`.floor<N>`), `events.<kind>` |
| Combat | `encounters.band.<difference>.group.<size>.*`, `normal_encounter_*`, `victories.starting_level.*`, `encounters.fought/kept/flights/rescues`, `injuries.*` |
| Society | `career.<name>`, `career_changes_per_player_permille`, `town_stayers`, `friendships`, `story.<storylet>` (non-repeat matches), `groups.*`, `relationships.*`, `renown.*`, `cast.*` |
| Economy | `wealth_gini_permille`, `upgrades_by_players/npcs`, `raider_weapon_plus_p50`, `commitments.pay.*`, `material_price_spread.<item>`, `ledger.*`, `water.*`, `game.*` |
| Knowledge | `hidden_knowledge_ever_share.<place>.d<day>`, `propagation_hops_p50`, `misinformation_*`, `events.lie` |
| Commitments | `commitments.<kind>.<state>`, `obligations.*`, `raid_attendance_rate_permille`, `forecast.<class>.<band>.proposals` and `.accepted` (proposals put to someone, by class and by band of the proposer's expected answer, `none` where they had none) |
| Cognition | `voluntary_switches_per_player_day_milli`, `completed_intention_duration_*`, `career_aligned_waking_share_permille`, `method_5gram_diversity_permille` (targets: [agents.md §13](agents.md#13-anti-flatness-metrics)) |
| Evaluated gates | `funnel.<stage>.attempts/.passed/.rate_permille/.refused.<reason>`, per boss `funnel.boss<ID>.<stage>.*`, `funnel.boss_count`, `instrumentation.state_bytes` |
| Cost (batch only where noted) | `elapsed_micros`, `decisions_per_second`, `ns_per_decision`, `day100_ns_per_decision`, `story.recognition_micros`, `peak_allocation_bound_bytes` (batch), `beliefs_p50/p99`, `edges_p50/p99`, `chronicle_bytes_per_player_day` (raw), `chronicle_storage_bytes_per_player_day` (encoded), `snapshot_bytes` |
| Memory of the living | `beliefs.living_p50/_p90/_p99/_max`, `beliefs.at_limit_permille`, `beliefs.kind.<kind>`, `beliefs.kind_most.<kind>` (the most one living person holds, against its cap) |
| Incidents of the living | `incidents.living_p50/_p99` (held per person), `incidents.holders_permille`, `incidents.kind.<kind>`, `incidents.source.<took-part\|saw\|told\|read\|board>`, and `incidents.without_deed` of `incidents.of_a_deed_kind`: incidents whose kind names a deed, and how many of them their holder keeps with no deed belief of that kind about the doer; `incidents.without_deed.<took-part\|saw\|told>` splits those by how the incident came, and `incidents.without_deed.holder_at_deed_cap` counts those whose holder already keeps as many deed beliefs as the `deed` fact kind's cap allows. Absent from a pack with no incident kinds |
| Impressions of the living | `impressions.holders_permille.<impression>`: of the living, the share (permille) who hold that impression of anyone, and `impressions.named_by_events.<impression>`: the events whose reasons name it (a `ReasonRef::Impression` term; once per event however many terms). Absent from a pack with no impressions; both are zero everywhere with `impression-limit 0`. An impression held by no one in three seeds, or by more than half of the living, is rewritten or removed |
| Narration, tempo | `narration.kept_fights`, `narration.summaries_citing` (batch only); `tempo.*` |

**Funnel.** `funnel.*` reads passive gate tallies rather than reconstructing refusals from the chronicle. Each invocation
passes or records one immediate refusal; `attempts` counts evaluations and `rate_permille` is the passed share of that
denominator. Repeated candidate queries can count one person many times, so these rates are not the share of one stage's
people who reached the next, and a never-evaluated gate has no rate. Boss rows are keyed by the boss's dense pack ID,
keeping a field boss apart from the boss whose fall completes its floor; variants must preserve the boss mapping when
keys are paired. Gate and refusal names are the enums in `crates/sim/src/instrumentation.rs`; `funnel.schema_version=1`
identifies the catalogue (a rename or change in meaning needs a bump); within it an absent count row is zero, and a batch
without the metadata establishes no zero. `instrumentation.state_bytes` counts the tally tables' state, shared by the run.
Reading the funnel is worked through in [INSTRUMENTATION.md](INSTRUMENTATION.md).

**Society counters.** Raid calls, sign-ups, musters, attempts and their failures by reason are
`funnel.boss-called`, `boss-signup`, `boss-muster`, `boss-attempt` and `boss-win` (with
`climb.floor<N>.boss.raids_announced/raids_mustered/attempts`); boss surprises and guild acts are
`events.boss-surprise`, `events.guild-meeting-called`, `events.guild-vote-cast`, `events.guild-order-given`,
`events.guild-standard-used`, `events.guild-fact-pooled` and `events.guild-pool-consulted`; every duty's end by kind
is `funnel.commitment-outcome` (a no-show and a leaving-early under one reason). These gates are read as
`funnel.<stage>.attempts/.passed/.refused.<reason>`:

| Stage | Counts | Passed / refused |
|---|---|---|
| `muster-briefing` | boss-pattern beliefs told between raiders when a raid forms, per boss | passed: one per telling; `no-useful-fact`: a muster at which nobody held a pattern |
| `guild-order-carried` | guild combat orders that entered a fight with a fighter, when the fight settled | passed: the fighter gives the issuer some authority and can be bound; `distrusted`: none. Obedience inside the fight is not measured |
| `quartermaster-issue` | supply rounds of a guild with the quartermaster standard at its hall | passed: a draught issued; `missing-items`: no draught in the store; `no-room`: nowhere to hang or carry it |
| `promise-broken` | duties ending broken, by reason | refused only: `no-show`, `left-early`, `insufficient-col`, `missing-items` (goods unavailable) |
| `no-show-fitness` | duties ending as a no-show, read from truth when written off | passed: neither of the others; `hurt`: hit points at or under `emergency-hp`, or fatigue at or over `emergency-fatigue` (where the native agent puts rest before an appointment); `nerve-withdrawn`: collapsed, wandering or withdrawn. Withdrawal is tested first |

`promise-broken` and `no-show-fitness` carry a per-boss row for raid sign-ups.

The roster question, "do musters fail for want of numbers while people who met the level ask stayed unsigned?", is
answered from truth at each muster that failed as `too-few-signed`. Eligible is living, at or over the boss's
`raid_min_level`, not signed to that call (the caller counts as signed) and in no raid. All four carry a per-boss row (`roster-weighed` is what people saw, not truth):

| Stage | Counts | Passed / refused |
|---|---|---|
| `roster-unsigned` | eligible unsigned people, summed over failed musters | `passed` is the sum (`attempts` equals it) |
| `roster-unsigned-present` | the part of those standing where the caller stood at the muster | `passed` is the sum |
| `roster-could-form` | failed musters | passed: signed eligible people plus eligible unsigned reached `raid-min-size`, so the muster could have formed; `too-few-signed`: they did not |
| `roster-weighed` | choices (answering a call, keeping a sign-up) where the visible roster added something | passed: the roster decided it; `utility`: it did not |

**Combat.** `encounters.band.<difference>.group.<size>` holds `attempts`, `deaths` and `death_rate_permille`; difference is
each participant's pre-fight level minus the monster's base level, size the initial living group; each initial participant
counts once per regular encounter, boss combat excluded. `victories.starting_level.<level>` counts winners still on the field
at their level before encounter XP; `encounters.flights` people who left a fight still going, `encounters.rescues` people
brought back after going down; `injuries.permanent`, `.serious` (severity 2 or more, will mend) and `.light` the wounds the
living carried out of encounters.

**Misinformation** metrics count distinct injured player and episode pairs with positive HP damage.
`misinformation_caused_harms` is a conservative lower bound (a recorded fact used for the selected action was wrong against
truth at action start, or a boss attempt rested on a plan wrong about a phase the fight reached); a wrong belief held, a
future assumption or a missing briefing does not establish attribution. `misinformation_injured_episodes` counts all injured
pairs, `misinformation_harm_attribution_unknown_episodes` those without an instrumented decision context, and
`misinformation_recorded_context_coverage_permille` is `(injured - unknown) / injured`.

**Outings and hazards.** `expedition.*` counts outings beyond a safe place ([architecture.md
§3](architecture.md#expeditions)): `begun`, `ended`, `out`, `kept`, `told`; the ended by `size.{1,2,3-4,5-plus}`,
`depth.{0..7}` and `ending.{home,turned-back,fled,wiped-out,boss-fell}`; their `fights`, `lost`, `col`, `minutes_mean`;
`raids` that marched. `trap.*` counts traps `set`, `sprung`, `spotted`, `disarmed`, `deaths` and `known_by`; `room.*`
hidden rooms `found` and `emptied`; `chance.<kind>` each chance event.

## 7. `bench`

`bench` runs seed 42 at each population in `--players` (default `100,1000`) over every built floor
with `--day-cap` (default 60). World content is `--content`; battle rules and narration are always
the repository's `content`. It appends complete metric rows (code identity, content and battle pack
fingerprints, population, cap, final hash, instrumentation flags) to `--output` (default
`experiments/bench.json`). Older rows without pack fingerprints remain readable and are not given
invented identities. It gates nothing: the
speed gate is the batch evaluation's (§8), read from an uninstrumented release build. Performance
work is in [PERF.md](PERF.md).

### Allocation and phase measurements

The default-off `allocation-audit` feature wraps the allocator in a counting one from the isolated `a2-allocation-audit`
crate; normal builds do not link it:

```sh
cargo run --profile iteration -p a2-worldlab --features allocation-audit -- batch --save-runs --seeds 1..10 --day-cap 60 -o batches/allocation-probe
cargo run --profile iteration -p a2-worldlab --features allocation-audit -- bench --players 100,1000 --day-cap 60 -o experiments/allocation-bench.json
```

Each seed worker counts its own thread. `allocation.total.requests` and `.bytes` count allocations (reallocations at their
full new size) during world initialization, simulation and sampled state accounting; compilation, run I/O, hashing, analysis,
reporting and child threads are excluded, and they are traffic counts, not live memory or RSS. `allocations_per_decision`
divides the whole runtime count by decisions; `direct_allocations_per_decision` and `ns_per_direct_decision` measure native
deliberation before turn application; `allocations_per_fight` and `ns_per_fight` actual engine invocations;
`allocation.{view,review,offers,decision,fight}` reports invocation counts, gross (nested phases included) and exclusive
request and byte counters and timings. Timings include instrumentation overhead and cannot establish the release speed gate.
For allocation stacks on Linux use [Heaptrack](https://github.com/KDE/heaptrack) on a dynamically linked, uninstrumented
binary (the pinned musl static binaries cannot use its preload); its totals include compilation and I/O and differ from the
scoped counter.

## 8. Evaluation

The go/no-go is decided from `evaluation.json` (written by `batch`) and a human review of
biographies; the decision is recorded in [DECISIONS.md](DECISIONS.md).

### Success criteria

| Gate | Passes when | How it is evaluated |
|---|---|---|
| `native_determinism` | the same seed gives an identical world hash from two separate native runs | `cargo xtask determinism` runs each determinism seed twice in separate processes; the batch evaluation also simulates every seed again in-process and compares the final hash |
| `replay` | a run replays from its initial snapshot and input log to its stored hash | the evaluation replays every saved run; `external_input_runs` counts runs with inputs. The scripted client (`experiments/external_replay.py`, [protocol.md §8](protocol.md#8-the-text-client-worldlab-play)) produces a separate witness. `evaluation.json` leaves that witness pending; `experiments/acceptance.py --external-replay-report` validates it against the fresh reference run's executable and content before clearing the acceptance helper's pending item. |
| `speed` | every run of the batch under 5,000,000 µs | elapsed simulation time of each run; `pending-release-build` unless worldlab was built in the `release` profile, `pending-uninstrumented-build` when an audit feature is enabled |
| `memory` | the sampled peak allocation bound under 393,216 bytes (384 KiB) per player | content and all world state except chronicle backing, sampled at the start, daily and at the end, so it can miss an intra-day peak ([architecture.md](architecture.md#11-memory-budget-per-player)) |
| `chronicle` | the largest `chronicle_storage_bytes_per_player_day` under 2,048 | the lossless encoded history, codec envelope and every dictionary included; raw postcard size is a diagnostic |
| `invariants` | no run's final world fails `validate_invariants` (col conserved except at documented sources and sinks, every item with exactly one owner or location, no player in two places, every commitment ending in exactly one terminal state) | `validate_invariants` on every run, and the property tests of `cargo test` |

`cargo run -p a2-worldlab --features memory-audit -- audit-memory runs/my-world` replays a preserved
run with passive allocation instrumentation, requires the saved final hash and writes
`memory-audit-diagnostic.json` with `peak_acceptance` set to `measured` and the actual auditor
executable identity. The measured peak includes a decoded commitment page held during validation
before cache eviction, and the tuning observer after its final events are recorded and before it
is cleared. The command writes `memory-audit.json` and succeeds only when that peak also covers
the saved daily sample and is under 393,216 bytes per player. Otherwise it exits unsuccessfully
and leaves no certificate. The report does not establish the release memory gate or make a speed claim.

### Emergence

A batch is judged on emergence only with at least three seeds, each run having the pack's population
and a 365-day cap; any other batch reports `diagnostic` with the counts. Each requirement must hold
in at least `floor(14 × seeds / 20)` seeds (two of three, seven of ten):

- every storylet the story pack marks `required` matches: today `recurring-party`, the same three
  people hunting together eight times ([STORY.md §5.1](STORY.md#51-the-corpus));
- `town_stayers` is positive: at least five people who lived past day 3 and after it were recorded
  nowhere but safe places and the lowest field, whose mean boldness is below the population's;
- the first built floor clears through normal simulation (`clear_day`).

Every other storylet is a diagnostic counted in `counts`. `clears_by_floor` counts the clears of the
floors above, and the range of first-clear days is reported against a 10-day target without a
minimum. Matches are recognised from recorded events and causal references, so the checklist is
computed, and the same matches become lines in biographies.

### Biography review

`batch` writes `biographies.txt` for the first ten seeds (five living and five fallen players each,
drawn from a stream seeded by the seed, with evidence IDs) and `biography-grades.csv` with an empty
row per player. Grade each of the 100 biographies 0 to 2 on: **Distinct** (could it be swapped with
another sampled life unnoticed?), **Coherent** (do the chapters follow?), **Relational** (did specific
other people change this life?), **Epistemic** (did what they knew or wrongly believed change it?),
**Material** (did money, items or skills shape it?), **Persistent** (multi-day pursuits, not just
reactions?). Pass: median total at least 8 of 12 and under 10% of biographies scoring 4 or less.
`qualitative-review.json` and `evaluation.json` carry `pending-human-grades`; the review stays a
required gate until a reader grades, and failing it sends the next work to cognition, not more
content. Model-driven life trials and a blind lineup are optional research and not built
(`not-required-for-mvp`).

### The verdict

`go_no_go` is `no-go-automated-gates-failed` when determinism, replay, the chronicle gate, the memory
gate or the invariants fail, a release build is too slow, or the emergence gate applies and fails;
otherwise `pending-hard-and-human-gates`. The automated gates never say go on their own.

## 9. One-run world history

`make run SEED=1` builds the iteration-profile worldlab, caches the executable once per code digest
in `runs/programs/`, runs one simulation with the exercise profile through its ending or `DAYS`
(default 90), saves the run (§2) and prints the new `runs/run.*/` directory.
The equivalent is `worldlab world --profile exercise --seed 1 --no-history -o runs/my-world`.
To generate HTML explicitly, use `make history RUN=runs/my-world` or a presentation build of `worldlab history runs/my-world --no-decisions`. `history.html` is one self-contained file with embedded styles and
scripts; it needs no server, network or model call, but it needs JavaScript (without it the page says
so and shows nothing). The iteration profile keeps the loop quick and does not certify the release
performance gate.

**Profile.** `make run` is an `allocation-audit` build and writes `profile-phases.txt` and `profile-samples.txt` into the run directory; see [PERF.md](PERF.md#profiling-a-run).

**Layout contract.** The report is a desktop page for viewports of 1200 px and wider, light and serif only,
offline, with no dropdown but a fight move's calculation (`report/tests/no_dropdowns.rs` fails on any other
disclosure); a page that runs long is summarised, never folded away. Printing sets out the chapters of the tab in
view, or the open sheet. Its look is one system, described in [DESIGN-SYSTEM.md](DESIGN-SYSTEM.md).

**Source and re-rendering.** The stylesheet, scripts (`minisearch.js`, `search.js`, `deferred-ref.js`, `app.js`,
joined into one module in that order) and templates (`templates/*.html`) live in `crates/worldlab/src/report/` and are
compiled into the executable. The stylesheet is one file in the page and the partials of `style/`, joined in the one ordered list `STYLE_PARTS` in
`report/assets.rs` (the cascade order is written nowhere else; the partials are listed in
[DESIGN-SYSTEM.md](DESIGN-SYSTEM.md)). A new partial is one file and one entry in that list.

`worldlab history RUN --assets crates/worldlab/src/report` reads the whole set from that directory instead, so an edit to
a partial, script or template is seen by rendering again with no rebuild; the directory must hold the whole set (each
partial named in `STYLE_PARTS`, the scripts and the templates), and a missing file is an error, never made up from the
compiled-in copy. `make history` builds the optional renderer and serves the page for the newest
`runs/run.*` or `RUN=dir`. The explicit `make refs` target also selects presentation
([OPERATIONS.md](OPERATIONS.md#reference-runs)).

**What the words come from.** A saved run keeps the telling pack it was made with, and `history` tells it in those words.
Words written since (the sheets' ledes and section claims, a sentence reworded) are read from the tree by naming it:
`worldlab history RUN --assets crates/worldlab/src/report --telling content` tells the run in the telling pack compiled from
`content/rules/telling/`, which a run saved before a template existed needs (the report calls the sheet-skeleton
templates by name, and a pack without one is refused). Neither flag changes the run: the pack and the assets are
derived from the tree and are not part of the world's identity or hash. The front page's own few words are the page's and
not the pack's, so a run of any age still has one.

**Icons.** A picture is written once into a table the script reads. Most are cut to what they draw; a few hundred are
512 px squares with the thing small in the middle, and for these the render reads the image's alpha extent
(`report/icons.rs`) and the table carries a CSS `object-view-box` that shows only the drawn part. The files are not
re-encoded or changed.

**Testing the page.** The report's own tests are `cargo test --profile iteration-test -p a2-worldlab --lib -- report::`
(layout contract, no dropdowns, one scheme, offline, every sheet's shape) and `node --test
crates/worldlab/src/report/search.test.cjs`.

**Derived files and replayed decisions.** The first render of a run decodes each kept day's state to
reduce it to an economy and writes the reductions to `economy-days.bin`. A day is read for its live
state alone: its checkpoint's digests and run identity are checked, but its histories are not
attached and the invariants the run validated before writing it are not validated again
(architecture.md §10), so the days are decoded side by side on the tools' workers. The file opens with the
digest of the executable that wrote it and is ignored and rewritten by any other build, and one that
cannot be decoded stops the render and is named. What a decision was choosing between is not part of a
run: its scoring is regenerated by replaying it with tracing on (§4). **`worldlab history` does that for
the page it writes**: for the decisions behind the chosen and answered events its rows open a why on
and for the last half day of each of the dead, from the stored day boundaries, on the tools' workers,
printing how many and how long. A page that links more than **3,000 decisions** (`decisions::CAP`) is
an error, never a page with some sheets lacking their scoring. `--no-decisions` writes the page without
replaying (its decision sheets then say once each that the run was saved without the scoring);
`worldlab world` writes its page that way so a run's own history is quick. `worldlab keep-decisions
RUN` replays once and writes `decisions.bin`, which `history`, `prose` and `motive` then read instead
of replaying. A replay needs the engine that made the run, runs only the days some wanted window
touches, three stretches at a time, and its decisions are kept in `decisions-replayed.bin` beside the
run, bound to the executable, the final hash and the wanted windows, so the next `history`, `prose` or
`motive` by the same build reads them (another build replays again and replaces the file). `prose`'s
stand-in directory leaves both caches out. A kept decision is cut down to the four best ways of going
on that were open, the one chosen wherever it ranked, the four heaviest terms of each, how the way in
hand stood against the best other, the three best ways of living, the promises due with what keeping
each scored against the best other course, and the beliefs it rested on as held, with what was so that
minute where the pack can say and whose word each was. Memory, the shared-world design and measured
costs are in [PERF.md](PERF.md#report-budget).

### How the page is built

Templates are Jinja, rendered by `minijinja`. A renderer gathers what a panel or sheet says as values (figures, sentences,
the coordinates of a drawing's marks) and names the template that lays it out; a name a template uses that was not given, or
a missing template, stops the render, and what a renderer passes with `assets::html` is markup written as is while anything
else is escaped by the report's `escape`. Shared parts are macros in `templates/ui.html`. The tags written hundreds of
thousands of times a page (a mention, a library entry, the fragment bank) are scalar templates (`report/assets/scalar.rs`):
named slots only, compiled once into literal pieces. A fight's blow-by-blow is written by `a2-battle-text`. Panels are
registered in `report/panels.rs` (title, anchor, place around the chapters, visibility rule, renderer; the same order drives
the guide and story); person and fight sections have ordered registries in `report/person.rs` and `report/fight.rs`, so a new
panel or section needs its renderer and one registry entry. `app.js` knows nothing of kinds: a mention names a key and each
tab's library holds one entry per key (`report/sheets.rs`).

### The page

Repeated mentions share one entry in the page's library, so each player biography is generated once per tab and stored
once. What a tab tells is its stretch, in these parts, each a destination of the guide or the front page:

1. **The front page**: the claim, its facts, the lead story, the others, the finds and the losses (below).
2. **The stories** (`#chapter-N`, from 0), read from the one grouping every surface shares (`worldlab episodes`): the
   falls of a floor's lord pinned first with what each cost, headlines whose turning event carries stakes, episode cards
   (the weightiest deaths in full, then the best of the rest; the front page tells at most five lines no card stands
   behind and leaves the rest to the meanwhile), a meanwhile of the best eight notable single events and recognised
   stories no card took in, the records, the gazette (the last seven days, up to three towns a day, two things each,
   skipping what a surface above told) and the ending, which says how the floor or run ended (a stall or still-running
   boundary included).
3. **The ledgers**: the economy (`#economy`), the kitchen
   and the line (`#work-bouts`), notable events (`#events`), notable works (`#works`), notable expeditions
   (`#expeditions`), companies and households (`#groups`), bands and guilds (`#bands`), the Monument (`#monument`), fame
   and karma with the crime ledger (`#renown`), what was known (`#knowledge`), notable things (`#things`) and small
   wonders (`#moments`).

A reader lands on the tab of the floor still being climbed, or the World tab when every floor is cleared. A tab is two
things side by side: the **guide** at the left and the **front page** beside it. Destinations are not scrolled to; each
opens as a sheet over the front page.

**The front page** says one claim and then little else, the length of a screen or two (`report/front.rs`, `story.html`): a
kind line ("The world · seed 1", and how the run ended where it stalled at its day limit or everyone died), the claim as
the page's title ("Two floors fell in 90 days, and nine died"), at most four facts under it (the next floor's boss still to
fall, bands founded, thefts, duels), the timeline, drawn once (a sentence of what the days say, then the floors, the
living, raids, kept fights with a dagger for each death, the notable finds, col in the purses, and the day a floor fell in
the accent; a floor's tab draws its own floor and its stretch), the lead story (the one whose dead were
mourned most, else the first told) with its first paragraphs, and under it two columns: "Worth noting" (five finds, the
largest and the first of their kind leading, then "and N more") on the left, and on the right "Also told" (two other stories
as headings, then "and N more stories") and "Lost" (a name alone with what took them, up to five of the most mourned, then
"and N more on the Monument"). Every dated row leads with a 56-unit strip of the tab's days and a mark at its day. A floor's
tab tells how its floor fell, opening with the call, and lists its places instead of the claim's wider facts; an unfinished
floor draws the way to its boss in ink and says what the map's numbers count. Every "and N more" is a link to the
destination that holds the rest.

**The guide** is the sidebar: the floors (World first, then one per floor completed, the unfinished one last), then
the destinations in the groups "Read" and "Look up", then Search. `report/panels.rs` is the one table
of destinations, each with its panels, anchors and visibility rule (a destination a tab has nothing for is left
out). A story has an address of its own (`#chapter-N`) and opens from the front page or the stories list.

The Floor guide (`w`, or People in the guide) is the first screen of the tab's directory: a band of its bosses, then
the first ten people by standing, the first dozen creatures and the first ten places, each ending in the link ("and 90
more, searchable") that opens the complete directory (`directory-all`). That lists the tab's first `LISTED_PLAYERS`
(200) by standing, the first ten as rows (place, name, experience, level) and the rest by level as running lines of
names, then the places by floor with one link to the places no one has been to, and the creatures by level; its field
opens the page's search (`/`). People are ranked by experience; the fields they could be ranked by are named, not
sorted (equal ranks go to the lower player id). A destination, a story and every sheet below are opened the same way
and look the same.

**The sheet shell** (`report/skeleton.rs`, `templates/skeleton.html`) is one shape for every kind of sheet: a kind
label and title, a lede, a strip of facts, then sections, with the shape and budgets in
[DESIGN-SYSTEM.md](DESIGN-SYSTEM.md). The shell refuses a strip of more than four facts (`MAX_HIGHLIGHTS`) and cuts
a list to five rows (`MAX_ROWS`), and a section with nothing in it is not written. The macros are in
`templates/ui.html`, so a new sheet is its renderer with these and a registry entry. Where there is nothing to open,
a count is plain text, `span.detail.caption.count-more`.

**Sheet keys** are unchanged: a destination's body or a story's is `section-{destination or chapter}`, and every other
key is the scheme in "Mentions, tooltips and sheets" below. The address `#world/KEY` names a tab and what is open.

The seed appears in the page title and the front page's kind line only. A sheet shows only what says something new.
Wallet-loss events stay in the chronicle (and can still affect drift) but are omitted from life-story beats and causal
prose. The words of a lede, a section's claim and a count are telling-pack templates
(`content/rules/telling/sheets-skeleton.kdl`, required by name so a pack without one is refused when compiled); the page
only fills their tokens, and a counting template has a `many` wording.

**The Monument** (`#monument`, `report/monument.rs`) is every death of the tab's stretch in order, each a sentence that
opens the death's sheet, with who mourned them. A death names the spouse it left widowed and counts as mourners only those
who did not die within the hour; past three mourners the card says how many and names the closest, the widow first.

**Stories.** Events are joined into scenes and folded into stories before they are told (`analysis::episodes`; the
edges, folds and told-once ledger are in [STORY.md §6.4](STORY.md#64-the-tellers)). A boss's fall is told from the
fight, never from the list of those who went in, and a floor's first fall comes before any other lord's. A raid list
is one line per boss: how many marches mustered, over which days, how many broke up before going in, which one
decided it.

### A tab per floor

The page has one tab for each floor the run completed, holding the history as it stood at the minute that floor's boss fell
(the floor's snapshot, §2): standings, every sheet with the life story as far as it had gone, the fights kept by then, and
the people, creatures, places and bosses reached by then. If anything was recorded after the last completed floor, the floor
the run was on gets a tab labelled unfinished. The **World** tab comes last, stands at the end of the run, tells all of it
and is shown first. A floor's chapters tell what was recorded after the floor below fell up to its own moment (what they say
of how things stand is the tab's moment's, and a pattern is told in the tab whose stretch holds some of its evidence); its
panels cover only its stretch and its floor's own places, and fame and karma are standings at its moment.

The floors are a pager at the head of the guide, World first, then each floor in order (the unfinished one says so). `history.html#floor-1` shows that
tab, `#floor-1/p0` opens player 0's sheet as that tab has it, `#floor-1/chapter-2` goes to its third
chapter; a name with no tab before it (`#p0`, `#chapter-2`) means the World tab. Choosing a tab is a step
in the browser's history; opening and closing sheets rewrites the address in place; switching floors
keeps the scroll position. A sheet is stored once under its key, as the last tab that has the key wrote
it (the fullest account): it is told to the end of the run so far, and where tabs would have told it
differently it ends with "Told so far: day N, at the end of the run". A sheet serves every tab that
opens it and every entry it opens, so no link in it is dead. Only the Floor guide and the complete directory are a tab's
own view (`data-floors`), and a player mention inside an entry takes the shown tab's complete directory for where that
player stands.

### Mentions, tooltips and sheets

An entity or a term the prose names is a mention: a short link that opens its entry. The link policy (`report/cards.rs`,
applied to the finished markup and measured by `prose`):

- **A card links a target once.** A card is the outermost list item, table row, paragraph or definition around a link. A
  later mention of the same target in the card is the same words opening nothing (`.ref.quiet`); the next card links it
  again. A heading's links are not repeated in the lines it heads, a sheet does not link its own subject, and a term's
  tooltip is offered on its first mention in a card only.
- A **chip** (the small label that opens a fight, an outing or a notable work) is shown once to a section and once to a
  sheet, and is left out when its target is already linked in its card or its label repeats words of the line or heading
  above. A row of a sheet's facts that restates the opening line or an earlier row is left out.

**Tooltips.** Hovering briefly (120 ms) or focusing a mention shows what kind of thing it is, its name and one thing it
adds (the entry's own tip or its opening line as plain words). A tooltip is one level deep: a mention inside one links to
its sheet and opens no tooltip, so none leads to another or back to itself. An entry with nothing to say gets none, and
none reads "Reasons" or the label it hangs from. Links in a tooltip click; tooltips are announced through
`aria-describedby`; Escape closes a tooltip before a dialog.

**Sheets.** Clicking opens the full sheet as a floating dialog, except for an entry that is only its tooltip
(`data-only="tip"`: a click pins the tooltip) and a term folded into another sheet (it opens that sheet scrolled to the
term). Dialogs stack; Escape, the close button and a click on the dimmed surround dismiss the topmost only, focus returns
to the opening link, and the page behind is inert. The address names the topmost dialog, so `history.html#p0` (player 0)
or `#e12` (kept fight 12) opens that sheet directly. Keys (`Ref::key` in `report/sheets.rs`):

| Key | Opens |
|---|---|
| `p` | a player |
| `l`, `b`, `m` | a place, a boss, a creature |
| `k` | a kind of item (`k{id}g{grade}` for one grade) |
| `g` | a piece of gear |
| `s` | a lot: a followed count of food, drink, remedies or fish |
| `e` | a kept fight |
| `w` | a notable work, by the chronicle event it is told at |
| `x` | an expedition |
| `o` | a small wonder |
| `u`, `n{P}` | a band; every band one person has been of |
| `c`, `h`, `r` | a hunting company, a household, a raid's company |
| `y` | the why of a chronicle event |
| `d` | a death, by the player |
| `f{kind}x{a}x{b}` | a fact of note |
| `q{P}x{S}` | one person's work record in a craft |
| `t{counted}x{rarity}` | the followed things of one rarity |

Terms of the rules, the glossary and the Floor guide have keys of their own; an address may name a tab before the key
(without one it means the World tab). A sheet is stored for the tabs that mention it, so an address that names a tab
which does not hold the sheet opens it in the first tab that does, and the address is rewritten to that tab's.

**Folded terms.** Most terms of the rules are never read alone, so a technique, tell, piece of fighting gear, combatant
kind, body part or rules term is stored as its tooltip plus the key of the sheet it belongs under (`data-parent`), and its
explanation ends that sheet as a block under its own head (`<div class="fold" data-fold="{key}">`, `report/folds.rs`): a
technique under the item, creature or boss that carries it (one that only a weapon family grants, or every draught shares,
is a sheet of its own, which the weapon type's sheet lists one to a line); gear under its item or
creature; the rest under a glossary part. A glossary is exhaustive and flat: every entry one after another, alphabetical,
a name, its kind and its gist over its facts (`<div class="gent">`), never grouped. `glossary-stats` and `-words` are that
list. `glossary-conditions`, `-lore` and `-fight` are too long to read as one sheet, so each is a first screen (the rule that
holds for every entry, the kinds, the first few entries a line each, "and 173 more entries") and the complete list is
`glossary-conditions-all`, `-lore-all` and `-fight-all`, which the terms fold into. The places no one has been to are not
folded: `index-places` is a matrix by level and kind of names that open nothing more than their tooltip (the place's
description). Search finds a folded term by its own entry. Each entry is rendered once into an inert `<template>` library
however often mentioned and however many tabs open it; a mention carries only its key, so file size grows with entities and
terms, not mentions.

**What a creature fights by.** The exceptions are the rules a kind of combatant fights by, which are sheets drawn as the
thing they are titled with (`report/codex/bestiary.rs`, `templates/bestiary.html`): the kind itself (its blows as one
bar, its moves as bars on one scale of ticks with their tells on them, its armor, weapons and doctrine), one move (the
tells an opponent can read, tick by tick), a doctrine (its rules in the order the engine tries them and every kind that
fights by it) and a body plan (the split of the blows that land and its parts as a tree). A part of a body and a
creature's natural weapon are drawn inside the sheet they belong to, so a mention opens that sheet and no block of its
own is folded in. A kind whose creature this tab has not reached stays a folded term.

### Notable events, works, kitchen and expeditions

After its chapters a tab lists the notable things of its stretch in two sections chosen alike: **Notable events**
(`#events`) and **Notable works** (`#works`), which holds only what was made (a first of a recipe, the finest work of a
craft yet, a masterwork, a piece made to order, a prosthetic; the tangible list of `a2_analysis::works`). Person sheets
and the timeline carry the same lists. They keep a rarity score of their own, not the notability reckoning, read from
the chronicle with nothing resolved again. Each kind belongs to one of eight fields: water, table, bench, keys and
chests, books, home, counter, nerve.

- **Rarity.** An event keeps its kind's significance times `(limit + 1) / (limit + times)`, where `times` is how often
  the same thing happened in this world (the same fish, key, recipe tier, name or place, else the kind) and `limit` is
  one per ten people. Below half its weight it is not told, so what happens to more than about one person in ten is
  left to the tallies.
- **Firsts and largests.** Where being first is the point (a first catch of a fish, a hidden water, a first of a key)
  only the first is told, and any done to someone's order. Of a common priced kind (a shop sale or purchase, a fact
  sold, a trade between two people) only the largest is told.
- **Consequence and history.** Events of the same order, thing, tenant, nerve or mourned death each add a quarter of
  their own weight up to the work's weight; an event in a weightier work's story is told there; a work about a thing
  also counts what happened to the thing afterwards, up to the work's weight again.

A tab shows the best three of each field, no more than two of one kind, each a dated line with a chip (a sword for a
fight, a star for a notable work) opening a sheet: the line with its links, how rare, the rule the thing came by, the
figures from the packs and what the world kept, the terms two people agreed, and the rest of the story, as of the tab's
moment.

**The kitchen and the line** (a part of the Records destination, `report/records.rs`, when the run kept cooking or
fishing contests, `world.work.records`) is a glance, not a log: for each side, a histogram of its kept bouts by grade 1 to
5 from the worst to the best, a line of how many bouts were played and kept and how many slipped, and a bar for each dish
or fish (the most kept first, up to six, the rest counted). A person's bouts are on their own sheets.

**Notable expeditions.** Every time a person or group leaves a safe place is one expedition ([architecture.md
§3](architecture.md#expeditions)). A tab lists the notable ones of its stretch (the Records destination's "Outings that stood out",
`report/records.rs`, selected by `a2_analysis::expeditions::notable`), each heading showing at most three (`PER_NOTE`): **raids on a boss**
(a march that brought down its boss, lost someone or went in force of three or more, `RAID_COMPANY`; a call signed and
walked by one person who fought nothing is not listed); **the furthest down** (a record: deeper by floor then level than
every earlier outing); **the deadliest** (two or more lost, `DEADLIEST_LOST`); **the richest** (a record by col taken);
**what was found** (three hidden things or more, `FINDS_LEAST`; a chest does not count). An outing is listed once, under
the first heading it earns, in the tab of the stretch it set out in; one still out is not listed. Each line is the
outing's own name opening its sheet, with its day and the one clause that says why it is listed (`outing-facet-*` in the telling
pack; [STORY.md §6.4](STORY.md#64-the-tellers)). The wording is chosen in this order: someone did not come back (`-lost`), the leader went
alone and the sentence stands in a list (`-solo`), the leader went alone (`-alone`), it went down into the labyrinth
(`-deep`). An outing that turned back but brought something home is told as having come home; only a flight or a turn
back with nothing to show is a retreat.

An expedition's sheet is built like a fight's: a summary (how it ended, who set out from where and how far they got,
when, how long, led by whom, how many went, came back and were lost, its fights by outcome with how many the run kept,
what it cost and what it took and found; the test
`every_told_outing_of_a_real_run_has_a_sheet_whose_rows_agree_with_its_record` holds the log to the tally); for a raid
the call, signers and what became of each promise, the muster, who left, the plan phase by phase and the company sheet's
battle list (`r`); a nerve row per member; the route (`templates/place-routes.html`: safe ground, the field, then each labyrinth
level, a stop per place in the order walked, fights, finds, traps, deaths and a boss's fall marked where they happened
and opening their sheets); who went; the dated log (an outing whose log was not kept is told from the chronicle events
that name it and says so); and what happened to its people within a day of its end. An outing that weighed nothing is
counted and has no sheet.

### The story of a thing

A thing of note tells its own story on its sheet: it was made, has been tempered, is rare or better
(`ItemRarity::is_followed`), is a boss's prize, is a book or something written, or has changed hands; a
plain shop thing nobody did anything with keeps the short sheet. The sheet opens on the story in one line
(also what closes its tooltip), then the facts every piece has and dated lines, each person, place, fight
and thing a link: **how it came** (made by whom, where, how good and what the maker's craft reached against
the recipe, whose order and on what terms, first of its recipe or finest yet; bought; carried in on day one;
fallen in a fight; a last blow's prize; a quest reward; found; written), **every change of hands** and how
(by the terms of the agreement that names the thing), **each tempering and mending**, **the kept fights it
was carried into**, and **where it is** at the tab's moment or how it was lost. `a2_analysis::things`
builds it from the thing, the chronicle events and agreements that name it and the kept fights whose setups
carry it (the one thing resolved again is a kept fight, for its bearer's kills); `report/things.rs` words it.

Food, drink, remedies and fish are counted, so theirs is the story of a **lot** (one making or one catch; sheet key `s`):
who made it and from what, at what grade, who it was sold or given to, who ate, drank or used how many and what it did, and
what is left; what the record does not follow it says it does not. After what was known a tab lists its **notable things**
(`#things`): things and lots whose story weighs at least `WORTH_LISTING` (800: two changes of hands and a boss's fall, or
four changes of hands), the first five each with its story in a line and the count of the rest; a lower bar would list the
run's ordinary traffic.

### Economy, timeline and places

**Economy** (`#economy`, `a2_analysis::economy`, `report/economy.rs`): before the chapters, over the stretch the tab
tells (all of it to the moment for the first floor and World, what changed since the floor before fell for a later
floor). It opens on one sentence (the col the stretch began with, what came in, what went out, what the living hold),
then: **col in circulation by day** (a point at the stretch's first minute, at the start of each day the run kept a
snapshot of via `storage::saved_day`, and at the tab's moment, so every point is the world's own ledger; reading a day
restores and validates its world, most of the page's render cost); **where the col came from and went** (one flow
drawing); **Crafted, Fish caught, Food and drink eaten, Sold for col** (a bar per row by rarity; a row of
rare-or-better kinds links the things of that rarity the world followed); and **what one unit costs, by town** (this
week's shop price before haggling per stock and market town, with the change over the weeks and a warm or cool tint
against the stock's average, `World::stock_prices_by_week`). It is plain HTML, CSS and inline SVG with every figure in
the text or a `title`; a world in which nothing was made, sold, earned or spent has no section.

**Timeline** (the top of every tab's front page, not a destination; `a2_analysis::timeline`, `report/timeline.rs`): a
sentence of what the days say (which floors fell, who died and when, how many are alive), then rows of small drawings on
one scale from the start of the tab's stretch to its moment. Lanes: **Floors** (a bar per floor opened so far, dashed
while its boss stands, with a ring where someone first stood, a triangle per field boss fallen and a dot at
the kept fight that won it), **Alive** (a line that steps down at each death), **Raids** (a tick
per call, a ring per muster, a diamond per company through the door), **Kept fights** (those with a sheet in
the tab, tinted by outcome, with a dagger for each death opening the one who died), **Notable**
(events and works), **Col in the purses**, and the **Day** axis, with a dotted
line down every lane at each floor's fall. A mark for something with a sheet is a link like any mention.

A person's **lifeline** above the life story shows **Level** and **Purse** (a stepped line each), a thin bar per state
held (housed, wounded, infected, drunk, nerve broken) and courses of stress, karma and fame, each with dots at the three
changes that moved it most. Stress is read from the chronicle's nerve changes; karma is replayed from its judgments with
the world's daily settling toward zero and ends where the world has it, or on the day of death for the dead (whose sheet
states the karma it ends on); fame comes from the simulation's recorded daily tally of living holders' beliefs (a subject's
fame continues after death, but the lane stops on the day they died, as every lane does; propagation receipts supply no fame
values and missing history is never fabricated). Under it the dead ends are said in figures: the longest unbroken stay in one place,
a level not raised for a week or more, and the longest week-plus stretch no line of the story covers. Level, purse and
states come from the simulation's **day marks** (`DayMark`, 8 bytes, written the first time a person is asked what to do
on a day). A mark is that day's morning, so the level and purse lines close at the end of the life on the level and purse
held then, the same figures the sheet's head shows.

**Places** (a floor tab's map on its front page, not a destination; `a2_analysis::places`, `report/places.rs`): each floor reached is a **schematic** laid out from the
pack alone, so it is the same at every moment (first town at the left, each place in a column by how many ways it lies
from the town, the labyrinth and boss room as one column at the right). A way is a line (hidden dotted, closed dashed in
the boss's colour, its title giving the length and what a closed one waits on). At the tab's moment a place is a disc
tinted by its ground, sized by the people in it, with a square under it for each who died there. A place's sheet gives
its ground, level band, visitors, what lives there (encounter groups with creature, count, level, share of meetings),
who hunted and died there, what is to be found, what is sold and lived in, how dangerous the living take it to be
against what it is, and its eight weightiest chronicle events (deaths apart, two of a kind at most). A place of open
ground that a recorded outing went through opens on **the routes through it** (`templates/place-routes.html`, geometry
shared with an outing's route in `report/strata.rs`): every way walked is one stroke whose width rises with how many
outings walked it, with squares for the dead and marks for fights of note beside each stop. Only outings whose path the
run kept are read (`a2_analysis::places::traffic`), the latest 2,000, and a note says so when it applies.

### Who knew whom, why it happened, what people knew

**People who mattered** (`a2_analysis::ties`, `report/ties.rs`) are ranked by what passed between two people, never by how
often they met. Each kind of thing that passed counts its kind's authored significance, less the commoner it is in this
world (times `(limit + 1) / (limit + times)`, one per ten people), plus once more each time its count doubles; talk
weighs nothing. What passes is read from chronicle events that name both: friendship, hunting in one party, a rescue,
running and leaving someone, a fair trade, knowledge sold, a word kept or broken, a refusal, a shared home, mourning,
tending wounds, a falsehood found out, an outing, a lesson, an heir named. The drawing shows the person with the first
twelve round them in rank order; at most six rows follow, each one sentence from `a2_analysis::tie_tales` ([STORY.md
§6.4](STORY.md#64-the-tellers)): its arc (`tie-<arc>`: steadfast, soured, mended, owed, one-sided, rivals, estranged,
bereaved, brief), how they met, the act it turned on and where this person stands now. A **group** has its own sheet: a
company (`c`) is one exact roster that hunted in one party at least four times (`party-hunt` events), a household (`h`) a
home that has held two people at once, a raid's company (`r`) whoever was at its muster. A tab lists its notable groups
(`#groups`: the six companies with the most hunts, the six households the most people have lived in, every raid that
mustered); the bands panel (`#bands`) gives a card to each of the twelve largest companies still together with more than
one member.

**A why** is a digest of two to four sentences assembled from what the record holds (`a2_analysis::motive`; frames and
budget in [agents.md §12](agents.md#12-reason-codes)). Only a kind that declares `decided-by`, and the few that weigh
their reasons (a goal's adoption, achievement and abandonment, a change of career or plan), take the actor's reasons as
their own; any other kind is explained by the evidence its resolver recorded and the events its reasons cite. A row
links to a why only where the digest has something to say. A why sheet (`y`) is the event told; the digest, each
sentence marked *recorded* or *worked out again* (from a replayed decision or the state the run ended in); a line to
each kind of what it rests on; how the event came about and what followed; and the figures of a kept decision: *what
they were choosing between* in sentences without figures (when, how many courses were open, what they chose, whether
it was clear, a close call or kept against something that looked a little better, since a course under way is kept
unless another is clearly better, `method-margin`), every kept option as a dot on one line, a table of scores and
heaviest considerations in the pack's own words (`says`), and *what they believed that mattered* (whether true then,
what was so, whose word). The decision behind an event is its person's last before the event, within the longest an
episode runs and an hour. A **death** sheet (`d`) exists for every one of the dead: when, where, what killed them,
whether it followed from a false belief, the chain backwards from the last blow (the kept fight, who was with them, what
was still on them, what they were set on and believed of the danger) and their decisions of the last half day. A history
cannot tell what a follower decided (the choice was its leader's), check a belief no decision used against the world of
that minute, or say what someone died wearing (the kept fight's sheet has it when there is one).

**What people knew** (`a2_analysis::knowledge`, `report/knowledge.rs`, `report/facts.rs`): beliefs are read through
`knowledge::held` and nowhere else; a fact is said as its kind and what it is about in brackets (`zone danger of West
Field`). A **fact of note** has a sheet (`f`): every tracked fact anyone learned, from the propagation record, and every
fact of two untracked kinds (where a key falls, how a creature fights), from who holds it at the tab's moment. A tab
gives sheets to its first `FACT_SHEETS` (16) by col sold, then hearings. The sheet gives who first held it, how many came
to hold it or never heard, every sale, **how it travelled** (a tree on the run's day scale of the first thirty-six
holders, dashed where the telling was a sale), **who heard it wrong** and **what acting on it cost**
(`misinformation-harm` with the `wrong-belief-use` it cites). A person's sheet lists the facts of note they hold in
order, what they hold that is not so, what they sold and what they were first to hold; **What was known** (`#knowledge`)
names the best-kept secret, most-sold fact, costliest falsehood, whose word was most often found false and who was most
often first to know.

### Words, codex and player sheets

**Words before numbers.** A number is shown only where the reader could act on it: col, a count, a level, a plus, a day,
hours, an id a command takes, and vitality and damage in a fight's summary. Every other quantity of a person is read on a
**scale**, a ladder of words authored in `content/rules/world/scales.kdl` and read only by `a2_analysis::scales` (`II
(Journeyman)` on a ranked scale, the word alone on another: `fond`, `battered`), a mention of the scale's codex entry whose
tooltip gives the figure. A rule's coefficient is said as a percentage (`70%`, `12.5%`) or a multiple; the page prints
neither `‰` nor a bare figure out of a thousand, except the calculation view under a blow, which keeps every figure of the
engine's trace.

**The codex** (`report/codex.rs`) is the one place that names and explains a term, derived from the compiled packs the run
was saved with and never written per entry (a status says how long it lasts and stacks and what causes or ends it; a
technique its timings, cost, effect and tells; a gauge, condition, habit and scale their own parts), so a pack with more of
anything is explained without a change to the report. Only what no pack defines is worded by hand, in the tables at the end
of that file. Explanation text knows which words are terms and links a status, wound, gauge or stat it names (outside what
a telling quotes; an entry never links itself). World things and their fighting counterparts point at each other.

**A player's sheet** holds key facts (health, fatigue and stress as scale words), slotted skills with rank, conditions,
habits, acquaintance counts, last seen, map, injuries, the kinds of fact they hold beliefs in, a work block, a living
block, the people who mattered, the lifeline, the life story, the things of note they made and carried, equipment and
pack. **Figures** gives rank, total XP, wallet, place, fame level, hidden karma as a bar and the bands they have been of
(`n{P}`); **Standing** opens on health, fatigue and stress, each a bar beside its word with the figures in its tooltip
(there is no separate nerve, renown or bands section). **The life story** is the biography of `bio` as paragraphs (opening, one paragraph per chapter
headed by the days it spans, a closing, nerve lines apart); an outing among its lines is told by its verdict sentence
with the chip that opens it, once. The **work block** (`report/livelihood.rs`) gives the trade, a row per field with their
place in it ("2nd of 8"), best made things and catches, and what they have to work with; the **living block** meals,
drinks, nights by where slept and col on food, drink, beds and rent; empty rows and blocks are left out. A **work record**
(`q{P}x{S}`, `report/craft.rs`) lists what they made that the run still holds by kind and grade. Small drawings: *sparklines*
(`timeline::spark`) and *a death's last half day*. The dead are marked
wherever named, as things stood at the tab's moment: a hollow dot, quieter ink and a dagger.

### A fight's sheet

A kept encounter opens as a large dialog. At its head is the battle summary: the result, where, how long, whose blow felled
the last to fall; one row per combatant on every side (script arrivals included) with vitality at start and end, how they
left (alive, down, dead, fled, yielded), damage dealt and taken, and kills; then one row of who did what to whom for every
combatant who struck, was wounded or had a status put on them. Vitality and kills are the re-resolved outcome's own and
damage is added up from the log as the engine counts it (if a pack ever lets vitality change between blows unannounced the
summary says its totals do not add up). XP, Col and item loot to each recipient come from the kept fight's award receipt.
Below it: who went in (strength as a word of the health scale, any status entered in because of a condition, the shares
below which they drink and leave, draughts brought, old wounds); then the fight as the battle narrator tells it from the
record resolved again, a headline and blow by blow (the summary can be switched in). A blow that wounded opens onto its own
calculation (margin, guard, armor, wound) taken from the engine's trace, never recomputed. The blow by blow says what each
landed blow did (vitality delivered in the damage channel's name, statuses put on the target) and says damage no sentence
accounts for, such as venom ticking, between the blows, so it adds up to the summary. A boss attempt has the same sheet
("Boss battle" or "Raid battle", the boss named, the turns the fight took told).

It also carries how the sides met (recorded notice calculations and first moments), a tide strip, causal gauge chips
(`explain::fold_gauge_moves`), nerve rows with start and end bars and accumulated stress, a roster of approach, what was
in hand and stress before and after, and a heart panel naming the sustained turn, largest lift and earliest loss of
heart (a fight nobody turned has none). Participant views hide other fighters' exact gauges; the chronicler sees all.
In a telling the narrator marks which words name a combatant, creature kind, piece of equipment, its maker or a rules
term, and the report decides what a mention becomes: a fighter links to the player, a creature, boss or guard to its
sheet, a weapon or armor that went in to that very item through the bridge's key (or its kind), and what exists only
in the battle rules to its codex entry. Only the name is the link. Routine fights have no retained detail; run-wide XP
and levels come from the final body state and the chronicle has no level-up events. **A group is told once**: an
effect that falls on several fighters in the same moment (`deed`, `action-started`, `status-applied`,
`morale-state-changed`, `second-wind`) is one sentence naming up to four of them (past that the first three and how
many others), and their gauge chips are grouped alike (`choruses` in `a2-battle-text`); a beat with damage, a sweep, a
storylet or an event that must be told stays its own.

### Search, fame and presentation

The page embeds MiniSearch (vendored, MIT licensed; provenance in `report/vendor/minisearch/`) and needs no fetch or
server. The Search button or `/` opens a floating dialog; Escape or `x` closes the topmost tooltip or dialog; `w` opens
the Floor guide. Search covers the shown tab (every library sheet, its chapters and overview panels) by title (weight 6),
kind (2), tooltip summary (4) and full text (1); accents and case are folded, only the last word matches as a prefix, a
word of four characters or more with a letter tolerates small typos, every word must match, at most 20 results show, and
what the page leaves out is not searchable. The index is built in the browser after the first paint and on each change of
floor. `report/minisearch.js` is generated from the vendored sources by `node
crates/worldlab/src/report/vendor/build.mjs` and committed, so ordinary builds need no JavaScript toolchain; `node --test
crates/worldlab/src/report/search.test.cjs` checks matching, `search.browser.test.cjs` drives an exported page (named by
`A2_SEARCH_REPORT`) with an existing Playwright installation, and
`report::tests::history_is_offline_escaped_repeatable_and_honest_about_stalling` checks that the page stays offline.

**Fame and karma** (`#renown`) has a card for the most famous by Fame level, a drawing of everyone's hidden karma as columns
either side of zero, and the last Registry posting with the weeks each name has been posted. Under them is the crime
ledger, which shows the reader acts no one in the world discovered. It is curated: Wanted names, Thefts, Bribes and
accusations, Duels and killings, each a strip of figures over every act of the kind and the five most notable as lines
(largest haul, largest sum, heaviest accusation, most dead then most watched then most famous, Red before Orange then the
largest open bounty), each with an outcome badge (green where the harm was answered, amber where part answered or open,
red where it stands). A kind with nothing in it is not shown, and a history with no wrongdoing has no ledger. **Small
wonders** are cards in the order first seen. A person's sheet has no journal of firsts: a discovery is rare (the pack's
`whimsy` rules) and told as a line of the life story.

### Size and scaling

The export is one self-contained file. Most bytes belong to its sheets. Each sheet is stored once across all tabs, so the
page grows with listed entities, not tabs times entities. Each floor tab lists only its stretch and floor places.

`report/sheets.rs` bounds several per-tab lists. `LISTED_PLAYERS` (200) gives people a directory row and a sheet by the
tab's standings. The directory says how many people are not listed. `FACT_SHEETS` (16) limits fact sheets. `FIGHT_SHEETS`
(5) limits kept fights other than boss fights. Every boss attempt gets a sheet. `BAND_SHEETS` (24) and
`EXPEDITION_SHEETS` (24) limit bands and expeditions. An item kind with positive inventory, a lot, an equipped item,
a fight reward, a recorded cooking or fishing bout, or a recorded first dish, fish, or plant has a sheet; other
item-kind mentions are plain text. Unchanged gear without its own story opens its kind's shared sheet when present;
otherwise it is plain text. An upgraded, graded, damaged, or storied instance keeps its own sheet.

Anchors are stored as `<a data-ref="p3">` (`anchors.rs`). Links inside a blow's calculation are built only when opened
(`deferred-ref.js`). The story, panels and Floor guide still grow with tabs, so a run of tens of floors is not yet a file a
browser should open.

## 10. Weekly world series

`worldlab weekly RUN` prints the stored series as JSON, including typed floor, skill, vendor and item IDs, interval
flows, holdings and the static price header. `columns` names each fixed-array money, service, flow and stock-price
column; `series` holds the stored evidence. It validates the saved run and reads its evidence without replaying. A worked
investigation is in [INSTRUMENTATION.md](INSTRUMENTATION.md).

Every saved run keeps `weekly.bin`: the initial state, a sample at each seventh elapsed-day saved-state boundary, and the
final state if it lies between boundaries. A sample carries its actual simulation minute and role (initial, weekly
boundary, final); an unchanged exact-boundary ending reuses the boundary sample; interactive saves replace one final tail
and its completion frame, and repeated saves do not add history per input. Sampling stays outside `World` and never
changes its hash or any observation.

For each built floor the series records the living there, their level and purse at p10, p50 and p90 (lower rank
`floor((count - 1) * percentage / 100)`, so p10 and p90 are not the minimum and maximum; empty floors have absent
quantiles), the counts housed, well-fed, hurt and infected, and the beliefs they hold in total. Housing counts people with
a home even while away; fed means holding the active well-fed condition; hurt includes lost health or a retained injury;
dead estates do not enter living purse or belief measures. The five crafts, fishing and first aid each record their living
practitioners (skill slotted or a career requiring it adopted, counted once) and output since the preceding sample, from
all retained lives' cumulative counters so death, moving floors or changing careers cannot erase production (craft output
counts finished works, fishing catches, first aid wounds dressed: different units).

Each sample also records the ledger's money sources, sinks and service payments, and item, stock and part flows (sparse, typed
IDs), plus the holdings that remain. The initial sample accounts for starting ingress; every later sample records the checked
difference from the preceding permanent sample (a replaceable final tail uses the last weekly boundary as its baseline).
Loading sums the flows, checks every sample's money and physical holdings and requires the accumulated ledger to equal the
final snapshot's. Town service fees and vendor shelf prices are authored, static within a pack and stored once in the
header; bulk stock prices are the current calendar week's runtime market quotes in `Stock::ALL` order, stored in each sample.

The header binds the series to the content and battle fingerprints, seed and retained population count; frames have checksums,
and a completion frame binds the final sample to the saved world's time and hash. Loading refuses a missing completion,
damaged frames, unordered samples, skipped complete weeks, unbalanced output or ledger differences, or a final sample
inconsistent with the snapshot; resuming a writer verifies the completed series first. Disk growth is one compact sample per
week plus the header (which grows with the pack's towns and vendors) and at most one replaceable final sample; these are
serialized costs, not resident allocation.

## Nerve inspection

Stress is a bar under Standing and a course on the lifeline of a person's sheet, the marks nerve tests left are ways
of life under Character, and the Floor guide names the three nerve measures among the fields people are ranked by. The metrics and what
they expose are in [STRESS.md](STRESS.md).

## Saved-run validation

Saved runs validate invariants at each day boundary before printing completion or writing a checkpoint. Snapshot writers
validate state before writing, restore full snapshots against the same packs and require an identical hash. A bad causal
reference reports its chronicle kind, event and source; causal links are supplied through the recorder rather than added
to a receipt afterwards.
### The checkpoint library

`make checkpoints` makes three reference worlds under `checkpoints/` (git ignores it) and checks them: a town of 200, a
spread society of 500 and a front of 1,000 people. `experiments/checkpoints.tsv` lists them with their options, the days
kept, the pack's fingerprint, and the hash of each checkpoint and of the day after. `make checkpoints WORLDS=town` takes one
world. On E2 the three take about 15 minutes to make, one at a time, and 400 MB; checking all seven checkpoints afterwards
takes a minute. Each is an ordinary saved run without its other snapshots, so start an experiment from one instead of from
minute zero:

```sh
worldlab diagnose-from checkpoints/front 60 2 --tuning candidate/   # a candidate's tuning, still reference
worldlab time-from checkpoints/spread 40 1                          # what a day costs
```

A mismatch means behaviour or the pack changed. Find out which; then `scripts/checkpoints.sh --record` prints new rows
for worlds made again from an empty `checkpoints/`.

### Validated short continuations

`worldlab diagnose-from RUN DAY|latest DAYS [--tuning DIR] [--profile NAME] [--fork] [--measure]` restores the saved day checkpoint
with its own release packs, then emits format-1 JSON containing the executable BLAKE3 digest,
checkpoint state hash, pack fingerprints, decimal-string seed, initial invariant result,
and each requested day's reached minute, hash, invariant verdict, deaths and transition counts.
The counts are daily changes in passed signup requests, ascent arrivals, total personal
explored locations and summed player levels; signup requests are not distinct signers,
and level changes are not XP. The command returns an error after
emitting an invalid verdict if a boundary fails validation or is not reached. `--measure` adds the metrics of the world it
ends in, those `batch` reports, under `metrics`. It saves no run. A natural run end before the requested boundary is also incomplete under this exact-window
contract; use a fresh batch to evaluate early terminal outcomes. As with `time-from`,
`--tuning` replaces only tuning, curves, what the grounds hold, what bosses ask of a raid and what towns tell those who
come (`briefing`); other saved content is unchanged. Each day's `ready` says how many people came to the next boss's ask, how many of the ready
died or were left behind by a harder one, and how each band of levels below the ask grew and died. `ready` beside `days` says the same of the whole
window, by the ask it began with. Compare unchanged replay hashes with `time-from` and use fresh screens for
adoption decisions.

**A continuation keeps the run's profile.** Both commands report the profile they ran and the one
the checkpoint was made with, and refuse when the two settle differently. The shipped tuning
settles, so `--tuning content` on a reference run is refused: `--profile reference --tuning content`
keeps it a reference run, and `--fork` allows the change. `--profile reference --fork` on a
production checkpoint measures one against the other from the same day without rerunning the days
before it. A reference run does not say how production settles, so that fork also needs `--tuning`.
`game --load` refuses a save made with another pack or profile.

**An interrupted run.** `world` writes a checkpoint every day and its histories on day 1 and every
fifth day, so a killed run can go on from the last day its histories cover: at most five days are
lost. `latest` names that day, in both commands, for a run with or without its `meta.json`. The
continuation reaches the same daily hashes as an unbroken run's; compare it with `diagnose-from`
or `time-from` on the unbroken run and not with the final hash `world` prints, which also covers
the end of the run.

`worldlab diagnose-from RUN floor:N DAYS` verifies the retained floor checkpoint against
the saved run and uses its exact minute as the start. Each reported boundary is 1,440
minutes after the previous one, even if the floor was cleared between day boundaries.
The diagnostic does not stop when another floor clears. The report identifies the start
and requested end minutes and lists floor clear minutes.

The initial frontier also fixes a cohort of living scouts and brokers no more than six
levels below its ask, including those above it. Initial and final rows retain those same
player IDs, including later deaths,
and expose levels, locations, held standing-boss beliefs and Clear Boss goals. Qualification
uses the reported ask; newly qualified members must be distinguished from initially qualified
members. These observations locate exposure gaps; they do not measure invited person-hours,
productive training or a causal recruitment gain. Attach source/patch, SHA-256 bundle and
checkpoint-file identities in the experiment sidecar before reusing a result.
