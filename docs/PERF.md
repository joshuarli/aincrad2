# The performance campaign

The first of the three campaigns in [ROADMAP.md](ROADMAP.md). Its purpose is to leave
a simulation that does no accidental work, before the enrichment campaign puts more
into every decision and ten floors multiply everything by ten.

The first part of this document is measured. The plan after it is not built.

## Where things stand

One world, seed 1, a hundred players, to the first clear (`worldlab run --seed 1`):

| | Before | Now |
|---|---|---|
| Allocations in the run (counting reallocations and compiling content) | 46.9 million | 12.3 million |
| Bytes allocated | 3.5 GB | 1.45 GB |
| Time per decision, median over twenty worlds | 103 µs | 64 µs |
| Release run, wall | 2.0 s | 1.5 s |
| Packages behind `worldlab` | 120 | 55 |
| `a2-cardinal`'s tests | about 160 s | 11 s |

A run makes about nineteen thousand decisions, so a decision still costs about 650
allocations, all told.

What got it there:

1. **The review cloned the whole observation.** Choosing a method wants the same view
   around the reviewed mind, and got it by copying everything the player could see.
   It now swaps the mind in and out. A quarter of all allocations.
2. **Views carried names.** Every person, item and place in a view had its name copied
   in, and every belief a line of text. Agents read ids. Names are now looked up by
   whoever shows something to a person. A third of what was left.
3. **The `kdl` crate.** Reading 28k lines of content took 9.4 million allocations at the
   start of every run. The compiler's own reader takes almost none, and made the
   compiler's test suite fifteen times faster.
4. **The mind was copied three times a decision.** Once now.
5. **Dependencies.** `clap`, `kdl`, `miette`, the browser and contract toolchains are
   gone.

Where the 12.3 million that remain go:

| Share | Where |
|---|---|
| 44% | building the observation: about 250 small vectors per decision (inventory, relationships and their memories, 128 beliefs, routes, vendors, commitments) |
| 12% | matching and expanding storylet offers |
| 8% | scoring methods |
| 4% | binding methods, routes |
| 3% | the battle engine (about 210 allocations a fight) |

## The plan

In this order. Every milestone ends with the tests green and a forty-seed batch whose
behaviour metrics are identical to the one before it, unless the milestone says it
changes behaviour.

| # | Milestone | Does | Done when |
|---|---|---|---|
| **P0** | **A number to steer by** | allocation counting inside the repository; allocations and time per decision, and per fight, in the batch metrics; a bench at a hundred and at a thousand players | `worldlab batch` reports allocations per decision; the numbers above are reproduced by a command |
| **P1** | **Ids, finished** | the `Named…` wrappers become the ids they hold | no `Named` type is left; behaviour identical |
| **P2** | **Names resolved once** | every content name the code refers to becomes an id when the pack loads | no rule compares a content name at run time; a misspelt name fails at load; behaviour identical |
| **P3** | **A borrowed view** | deciding reads the player's own state in place and computes only what is derived | under 80 allocations a decision; an owned view built from the borrowed one equals the old one, by test; behaviour identical |
| **P4** | **Loose ends of a decision** | turns validated without a second view; small fixed-size lists off the heap; rejected turns counted | under 65 allocations and 40 µs a decision |
| **P5** | **Offers that scale** | storylet candidates found by index, not by scan | a thousand players run sixty days in minutes; behaviour identical at a hundred |
| **P6** | **Belief churn** | who is alive is known as a set, not a hundred beliefs | judged by batch and `worldlab compare`: this one changes what people remember |
| **P7** | **A thin build** | card tooling in its own crate; shared packs in tests; the report emits only what it links; `agent.rs` split; stale files gone | clean tool build and the whole test suite each under ninety seconds; a report under 2 MB |
| **P8** | **serde, decided** | the binary format becomes ours, or stays | a decision with numbers behind it, recorded |

### P0. A number to steer by

Everything above was measured with a sampling allocator in a scratch checkout that is
not in the repository. A campaign cannot be steered by a tool that lives in `/tmp`.

Put the counter in the tree: a global allocator that counts, behind a feature of
`worldlab` like the existing `memory-audit`, reporting allocations per decision and
per fight into the batch metrics, with the call-stack sampling available on request.
A counting allocator is one `unsafe impl` of about twenty lines; the workspace forbids
`unsafe`, so it lives in a crate of its own that permits it, is compiled only for
measurement, and is never linked into a normal build. That exception is the owner's to
allow. Without it the alternative is the operating system's tools, which are slower to
use and do not attribute by phase.

### P1. Ids, finished

`NamedPlayer { id }` and its dozen siblings are now wrappers around one field. Replace
them with the ids. No speed in it. It removes a lie from every type name and about four
hundred `.id`s, and it shrinks what P3 has to rewrite. Mechanical.

### P2. Names resolved once

Code still asks for things by string: `record("career-change")`, `fact_kind(content,
"vendor-price")`, curves and considerations found by name, `def.complete ==
"knowledge-sales-at-least"`, a memory's kind tested with `contains("broken")`, a trait
found by `"boldness"`. Resolve every name the code refers to into an id when the pack
loads: a table of well-known ids in `Content`, filled and checked by the registry that
already lists these names. A typo becomes a load error instead of a branch that never
fires, and a string comparison becomes an integer one.

### P3. A borrowed view

The biggest thing left. Deciding still builds an owned copy of everything a player can
see, then throws it away. Most of it is the player's own state (beliefs, relationships,
inventory, commitments), which could be read in place. Give decision code a view that
borrows from the world and computes only what is truly derived (who is here, what
vendors quote); make the owned `Observation` from it only when a view leaves the
process or is kept.

Rule 2 (agents cannot see the world) holds as long as the borrowed view exposes
exactly what the owned one does. A test builds both for every player of a finished
world and requires them equal. The cost is that `agent.rs` is five thousand lines
written against the owned types; P1 and P2 are ordered first to make it smaller.

This is the milestone the enrichment campaign depends on: conditions, a sheet, stocks
and a home all join the view.

### P4. Loose ends of a decision

- **Validating a turn builds a view again.** An act taken through a storylet offer is
  checked by observing the player a second time and recomputing the offers. Pass the
  offer that was taken, or check it against the world directly.
- **Small things with fixed sizes.** A mind has at most three goals; an intention a
  handful of steps and three reasons; a goal's abandonment record two or three
  entries. Each is a heap vector. A fixed-capacity vector in `a2-base` (no dependency)
  takes them off the heap.
- **Three tries a decision.** A rejected turn is decided again, up to three times, each
  with a fresh view. Rejections should be rare; count them in the batch metrics. If
  they are not rare, something is wrong with the method that proposed the turn, and
  that is the thing to fix.
- **The world owns copies of both packs.** Which is why probing a fight for an
  external controller clones 12.6 MB. Hold them by shared reference.

### P5. Offers that scale

Storylet matching is about a tenth of a run at a hundred players and the reason a
thousand-player bench did not finish in eleven minutes. Candidates for a role are found
by scanning everyone; index them by where people are and what role they could fill.
The ten-floor campaign needs more than a hundred people, so this gates it.

### P6. Belief churn

Every belief set sits at its cap of 128, and a visit to the Monument of Life churns it
with a hundred "is alive" facts. `learn` is still about 8% of a run because of it. A
set of ids believed dead would hold the same knowledge in thirteen bytes and free the
cap for things worth forgetting other things for. This changes what is believed and
forgotten, so it is a change to the game, judged by batch and by reading lives. It is
in this campaign because the cost it removes is a performance cost.

### P7. A thin build

What `worldlab` still links: `serde` and `serde_json`, `postcard`, `blake3`, `rayon`,
`lexopt`, and through the compiler `schemars`. Fifty-five packages, of which the
project's own are eleven.

- **Card tooling out of the compiler's library.** `schemars` (twenty packages) is in
  every tool's build only because the content-card checker lives in `a2-cardinal`'s
  library, and it is the larger half of that crate's build time (8.1 s with it, 4.4 s
  without). Move `cards.rs`, `import.rs` and `import_floors.rs` into a crate of their
  own that depends on the compiler. Nothing at run time reads a card.
- **`rayon` for two loops.** It runs seeds side by side and the battlelab suites.
  `std::thread::scope` over a shared counter does the same in about thirty lines and
  drops six packages. Measure first that the suites do not get slower: work stealing
  matters when tasks are uneven, and fights are.
- **Tests that rebuild the world.** `a2-battlelab`'s tests take about a minute and
  `a2-worldlab`'s half that, mostly compiling packs and running whole worlds again in
  each test. Share one compiled pack and one finished run per test binary.
- **`worldlab`'s tests depend on `a2-battlelab`** for three constants. Move the bounds
  they share into `a2-battle-text`, where the thing they bound lives.
- **The report is 4.9 MB** for one world, and half of it is codex entries: every
  technique of sixteen weapon types, on a floor where everyone carries a sword. Emit
  an entry only if something on the page links to it.
- **One very large file.** `crates/sim/src/agent.rs` is 5,057 lines, half of it tests.
  It compiles as one unit and every edit to a consideration rebuilds all of it. Split
  by what it decides (careers and goals; methods and binding; proposals and replies;
  travel and routes), tests beside each. Best done right after P3, which rewrites
  much of it anyway.
- **Stale things on disk.** `experiments/acceptance.py` expects run format 1; `web/`
  and its `node_modules` are untracked leftovers of the deleted toolchain; `batches/`
  and `runs/` grow by gigabytes a batch and want a `make clean-runs`.

### P8. serde, decided

On hold by the owner's choice. The numbers that would decide it: 302 derives, 136 of
them in `a2-battle`; `postcard` for packs, saves and the state digests determinism
rests on; `serde_json` for run metadata, metrics and the text client. The vendored
`miniserde` handles named structs and unit enums only, and JSON only. Three ways out,
cheapest first:

- *Keep serde, drop `serde_json` from the hot tools.* Metrics and metadata are simple
  enough to write by hand. Saves little.
- *Own the binary format.* A small `Encode`/`Decode` pair of traits with a derive we
  write (it only has to handle the shapes this workspace has), used for packs, saves
  and digests; JSON stays at the two or three places a person reads it. Removes
  `postcard` and most of what `serde_derive` expands to, and makes the digest a thing
  we define instead of a property of someone's wire format.
- *Extend the vendored miniserde* to tuple structs, data enums and the attributes in
  use, plus a binary codec over its data model. The largest change, for the same end.

The second is the one to do, and only if build time is still the complaint after P7:
a clean `a2-battle` is ten seconds, most of it derives.

## Not doing

- **A faster allocator.** It would hide the count without lowering it, and add a
  dependency. Lower the count first; then there is little for it to speed up.
- **Caching views between decisions.** What may change between two decisions of one
  player is nearly everything. An invalidation bug here is a determinism bug.
- **Threads inside a run.** Runs are already parallel across seeds. Within a run,
  order is the contract.
- **The battle engine.** About 7% of a run's time and 3% of its allocations, with a
  flat profile. Leave it alone until something above it stops hiding it. If it ever
  matters: the state digest is a full serialization per fight, and the legal-intent
  list is rebuilt per decision.

## Exit

- A decision allocates a tenth of what it does now and takes under 40 µs.
- A thousand players on one floor finish a sixty-day run in minutes.
- A clean build of the tools and the whole test suite each take under a minute and a half.
- Every behaviour metric of a forty-seed batch is what it was before the campaign,
  except for P6, which is judged for what it changes.

## How this was measured

A sampling allocator in a scratch checkout: it counts every allocation and records the
call stack of one in 499, built with inlining off so the stacks are readable.
Behaviour was held fixed throughout: world hashes where the saved shape did not
change, and every metric of a twenty-seed batch where it did. P0 replaces this with
something anyone can run.
