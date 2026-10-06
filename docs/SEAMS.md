# Seams: a short refactor before five campaigns

Status: **complete (A0–A4), verified 2026-10-06.** Campaign A of [CAMPAIGNS.md](CAMPAIGNS.md). It
changes no behaviour. Every step is proved by the same seeds ending in the same world
hash before and after (decoded state is compared across the format change). It has two halves: the seams five campaigns will build along,
and a performance budget set and met before any of them adds a feature
([PERF.md](PERF.md)).

## 1. Should the architecture be split into more crates first?

Partly. A short refactor is worth doing. A general split of the simulation into
system crates is not, and would cost more than the five campaigns it is meant to help.

**What the tree is today.** `a2-sim` is 33,700 lines, two fifths of the Rust in the
repository. Inside it, 10,700 lines are decision code (`agent/`), 9,700 are daily life
(`life/`), and the rest is the world, the scheduler, social rules, the bridge and the
dungeon. Nearly all of it outside `agent/` is methods on one `World`, in 27 `impl
World` blocks, mutating one state in one total order.

**Why not a crate a system.** [STRUCTURE.md](STRUCTURE.md) says a crate exists when it
separates a dependency set or a contract, and that is the right test:

- Life, social, dungeon and combat share one dependency set and one state. Rust will
  not let a second crate add methods to `World`, so each system would become
  extension traits or free functions over a `World` whose every field is public. The
  boundary would be drawn and nothing would stand behind it.
- The invariant that matters across systems is the total order of mutation, and a
  crate boundary does not express it.
- The collisions five parallel campaigns will actually have are not in system code.
  They are in a dozen shared places: the `Player` struct, the version constants, the
  ID locks, the chronicle kinds, the fight setup, the sheet of the history page. A
  crate split touches none of them.

**Where a crate is right.** Two places pass the test, and both pay for themselves in
these campaigns:

1. **Decision code.** Invariant 2 says agents cannot see the world. Today that is
   kept by convention and review: `agent/` lives in the crate that defines `World`,
   and two of its files name it (in tests). Every one of the five campaigns adds
   decisions that would like to peek (how famous am I, is my guild loyal, how
   stressed is she). In its own crate, below the world, decision code **cannot**
   name `World`: the invariant becomes a compile error. That is a contract in the
   document's own sense.
2. **The model both sides read.** Decision code and resolvers already share pure
   reckonings (what a pastime eases, what a stock is worth, whether a rod bites
   here) and the state types a view borrows. Those need a home below both.

It also shortens the loop the owner asked to keep tight: an edit to a resolver no
longer recompiles 10,700 lines of deliberation, and the two halves compile at once.

**What is done inside the crate instead.** The rest of the collision surface is
handled with module seams, listed in §3: one gateway for chance, state grouped by its
owner, consequences declared on chronicle kinds, a panel a file.

## 2. The crates after

```
a2-base ── a2-content ── a2-protocol
                 │
              a2-model      state types, the subjective view, pure reckonings
               │     │
        a2-agent     │      decide_view(&AgentView, &Content) -> Turn; never names World
               │     │
              a2-sim        World, scheduler, resolvers, bridge; calls a2-agent
```

| Crate | Holds | May depend on |
|---|---|---|
| `a2-model` (new) | the plain state a view borrows (items, beliefs, ties, memories, chronicle events), `view.rs`, `map.rs`, shared gate instrumentation, and pure reckonings over content and plain values | `base`, `content`, `protocol`, `battle` (for `Build` and wound types), serde |
| `a2-agent` (new) | all of `agent/`; fills the shared instrumentation types | `base`, `content`, `protocol`, `model` |
| `a2-sim` | `World` and everything that mutates it | as today, plus `model` and `agent` |

Rules added to [STRUCTURE.md](STRUCTURE.md): `a2-agent` never depends on `a2-sim`
except as a dev-dependency for tests that build a world; `battlelab check` asserts it
from `cargo metadata`, as it already does for the battle crates. Both new crates join
the float ban and the banned-name lint.

`Player` and world-owned scheduler and resolver state stay in `a2-sim`; a borrowed
view names its own fields through `Own`, rather than borrowing a complete player.
Decision APIs accept only the subjective projection. World-building decision tests now
use subjective observation fixtures, so `a2-agent` needs no simulation dev-dependency.
`worldlab`'s report and `life` stay modules. `a2-analysis` follows the moved field paths
without gaining a new dependency.

## 3. The seams inside

Each is a rearrangement of what exists. None adds a hook for something that is not
there yet; the campaigns add their own rows and fields.

### 3.1 One gateway for chance

Twenty-one `RngTag`s are drawn at about thirty sites, each opening its own stream and
rolling. Renown's karma must lean every draw made for or against a person, the page
must be able to say by how much, and Whimsy and Nerve add draws of their own.

- A content table `chance`: a row for each kind of draw that favours or harms a
  person (a drop, a find, a bite, a grade, a wound going bad, a trap's notice, a
  hidden room, who is taken). A row names its `RngTag` and which way is good.
- One function in `a2-sim`: `World::chance(kind, person, a, b, odds) -> Drawn`. It
  opens the stream the site opens today, draws, and returns what was drawn and the
  odds it was drawn at.
- Every such site calls it. Draws with no person on either side of them (weather,
  names, spawn) do not.

Refactored, it returns exactly what each site drew before. Renown later adds one term
inside it.

The table is authored as `chance-draw` rows in `rules/world/chance.kdl`: `chance`
already declares the dungeon's events and retains that meaning. A row's `good` is
`success`, `failure`, `higher`, or `lower`; a weighted or victim choice uses `choice`
because its numeric indices do not order favourable outcomes. Multi-draw streams
retain their generator through the gateway, including rejection and conditional
consumption. Weather, market prices, population generation and subjective offer
sampling retain their existing streams outside the person-bound outcome gateway.


### 3.2 State grouped by its owner

`Player` is one long struct and `World` another. Fields that belong to one system move
into a struct that system's module defines, as `player.making` already is: a person's
nerve (stress, mourning, the leisure record), their fighting carry (injuries, build),
their standing commitments and inbox. The world groups commitment and message
histories under the same owner. A campaign then adds one struct in its own file and one
field. The serialized layout changes, so `SAVE_FORMAT` is bumped once here.

### 3.3 Consequences on chronicle kinds

A chronicle kind has roles and typed fields, checked in `World::record`. The seam is a
list of **consequence lines** on the kind, each naming a role, applied in `record`
after validation and in the order written. This step builds the list and the
application loop and moves the first existing consequence onto it: the strain that
several resolvers apply by hand immediately after recording (grief, a feast alone,
and a promise broken). Nerve, Renown and Tempo then add line kinds (`ease`, `deed`, `karma`) without
touching each other's resolvers.

The first migrated lines are grief's measured strain, a feast spent alone, and a
broken promise's strain on its breaker and those let down. Promise strain receives
the precise terminated duty's reason as transient recording context: one person may
owe several duties, so the event's commitment alone cannot identify that reason.
The context is not saved and adds no chronicle field. Conditions and any nested
chronicle events are applied in the original order after validation.

Witnessed death remains in its resolver: the death schema names only the deceased,
and the witness strain follows inheritance, death learning and trait drift. Near
death strain follows its own trait drift, which can affect stress modifiers. Moving
these into the current recording loop would change either event actors or mutation
order. Daily strain and rent strain also retain their existing surrounding order.


### 3.4 A panel a file

`report.rs` assembles the history from functions across `report/`. It gains one
ordered list of panels (a title, a place on the page, a function), and each existing
panel becomes an entry. A person's sheet and a fight's sheet get the same treatment
for their sections. A campaign adds a file and one entry.

### 3.5 `make exercise`

The gate of [CAMPAIGNS.md](CAMPAIGNS.md) §3: three seeds, 180 days, three floors, the
exercise overlay, and a table of named counters read from the saved runs. The counter
table is a KDL file beside the overlay; a campaign adds rows. `make run` and
`make probe` take the overlay and their day caps from the same authored profile:
`run` and `exercise` use 180 days, and `probe` is the 60-day smoke. The history's
footer names the profile.

## 4. Performance before features

[PERF.md](PERF.md) has the measurements and the reasoning; this is the part of it that
belongs to this campaign.

The tree is not slow. Two hundred people cost about a ninth of a second a day, steady
from the first day to the hundredth, and a decision costs 62 to 73 µs. What is slow is
around the simulation: three seeds at once each run half again slower than one alone,
and a run directory is nearly a gigabyte of daily snapshots. So the work here is small,
and its point is the **budget**: a line drawn before five campaigns each add a little
to every decision and every fight, so that when a run doubles somebody can say which
milestone did it.

| Measure (200 people, 180 days, three floors, `iteration` profile) | Today | Budget | A milestone may not pass |
|---|---:|---:|---:|
| Simulation, one seed alone | 19.104 s at A0; 20.078 s after | 30 s | 45 s |
| `make exercise`, three seeds, wall | 70.129 s after | 90 s | 3 min |
| Per decision, day 100 | 82.519 µs at A0; 88.157 µs after | 90 µs | 120 µs |
| A kept fight resolved | 101.728 µs at A0; 103.594 µs after | 127.160 µs | 203.456 µs |
| A run directory | 2.650 GB at A0; 103.079 MB with a complete history after | 150 MB | 300 MB |

The work, in the order of [PERF.md](PERF.md): the phase table at 180 days; snapshots
weekly and at the end; why a batched seed is slower than a lone one; the largest phase
if one stands out; and the guard, which is `make exercise` printing each row against
the A0 reference and failing past the last column.

One thing found while measuring is not performance and decides whether these
campaigns can be judged at all: **no world reaches day 180.** The first floor falls
on day 27 to 40, the second floor kills more than it keeps, and the stall rule ends
the run 75 days later, on day 102 to 115. A0 lifts the stall rule in the exercise
profile so that a world goes on living whether or not its front moves
([CAMPAIGNS.md](CAMPAIGNS.md) §2).

## 5. Order

| | Milestone | Does | Done when |
|---|---|---|---|
| **A0** | **A baseline, and the gate** | record the world hash of six seeds at 60 days and one at 180, and the battle suites' output, as the reference every later step is held to; `make exercise` with an empty counter table; the exercise overlay, holding one line (the stall rule lifted to the day cap); the 180-day cap as the default of `make run`; the budget table's unmeasured cells filled in | the reference hashes and times are recorded in [PERF.md](PERF.md); three worlds run to day 180 |
| **A1** | **`a2-model` and `a2-agent`** | move files; widen visibility where the move demands it and no further; the `cargo metadata` assertion; STRUCTURE, AGENTS and architecture updated | every reference hash is unchanged; `make ci` passes; a file in `a2-agent` that names `World` outside `#[cfg(test)]` does not compile |
| **A2** | **Chance, state, consequences** | §3.1 to §3.3; one `SAVE_FORMAT` and one `PACK_FORMAT` bump | reference hashes unchanged apart from the snapshot's own bytes: the hash of the decoded state, the chronicle and every fight is the same |
| **A3** | **Panels** | §3.4 | the history of seed 1 is byte-identical before and after |
| **A4** | **The budget met** | §4: the phase table, weekly snapshots, the batch slowdown, the largest phase if any, the guard in `make exercise` | every row of §4 is inside its budget column, by the guard's own output; world hashes unchanged (snapshot cadence changes the run directory, not the world) |

The implementation evidence is recorded in [PERF.md](PERF.md): six 60-day worlds
and one 180-day world have byte-identical decoded state, chronicles and retained
fights after normalizing only the content fingerprint. All six budget targets pass.
Pure panel rearrangement reproduces seed 1's 60-day HTML exactly (SHA-256
`c99694da0b0c1d9a95eea4a0872f14f09839726a55c5724e5959242bf0b20ee7`).
The owner then authorized repairing existing narration quality failures, permitting
HTML changes for that correction ([DECISIONS.md](DECISIONS.md) D74). The simulation
comparison remains unchanged. The final combined `make ci` passes, including native process determinism and all
battle health suites. The narration suite covers 965 permille of significant
events after the authorized correction.

A0, A1 and A3 touch disjoint files and can be done at once. A2 follows A1. A4 follows
A0 and touches worldlab's storage and batch, so it runs beside A1 and A2. **No
campaign's feature milestone begins before A4 passes**, with one exception: Tempo's
T0 changes no rule, costs nothing at run time (it reads the log a fight already
writes) and starts at once.

**The gate is the hash, and for A4 the clock.** Because the simulation is
deterministic, a refactor that changes nothing can prove it: same seeds, same hashes.
That is the cheapest hard check the project has. No exercise counters, no reading.

## 6. What can go wrong

- **Visibility widens until the boundary means nothing.** Moving `state.rs` down
  makes fields `pub` that were `pub(crate)`. Acceptable for plain data in `a2-model`;
  not acceptable as a way for `a2-agent` to reach what the view hides. The view's
  backing stays private to `a2-model`, as its own comment already demands.
- **A reckoning that is not pure.** Some shared helpers take `&World` today for
  convenience. Each is either given the plain values it reads or stays in `a2-sim`
  and is not shared. None is given a `World`-shaped trait to read through.
- **The refactor grows.** It is finished when the four milestones pass. Anything
  noticed on the way goes in a list for later; a tidy-up that moves a hash is
  reverted.
- **A dev-dependency cycle surprises the build.** `a2-agent`'s tests build worlds, so
  it dev-depends on `a2-sim`, which depends on it. Cargo allows this, and `a2-sim`
  already does the same with `a2-cardinal`. If it slows test builds noticeably, the
  world-building tests move into `a2-sim/tests`.

## 7. Decisions

1. **Do it at all.** Recommended: yes, as cut here. The alternative is to start the
   five campaigns on the tree as it is and accept merge friction in a dozen files and
   an invariant kept by review while fifty new decisions are written.
2. **`a2-model` as one crate or two** (state and view; reckonings). Recommended: one.
   Two is a folder with a manifest.
3. **Whether `a2-analysis` should read `a2-model` and not `a2-sim`.** Recommended:
   leave it. It reads the chronicle and the world whole, and is not in anyone's way.
4. **How hard the budget is.** Recommended: as written. Between the budget and the
   stop line a milestone reports and goes on; past the stop line it does not merge.
   The alternative, reporting only, is how the first campaign's targets came to be
   unmet and unowned.
