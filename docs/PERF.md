# Performance and bloat: where things stand, and what is left

A working list. The first part is measured; the second is ideas in the order I would
take them, each with what it would cost. Nothing in the second part is built.

## Where things stand

One world, seed 1, a hundred players, to the first clear (`worldlab run --seed 1`):

| | Before this pass | Now |
|---|---|---|
| Allocations in the run (counting reallocations and compiling content) | 46.9 million | 12.3 million |
| Bytes allocated | 3.5 GB | 1.45 GB |
| Time per decision, median over twenty worlds | 103 µs | 64 µs |
| Release run, wall | about 2.0 s at the start of the optimization pass | 1.5 s |
| Packages behind `worldlab` | 120 | 55 |
| `a2-cardinal`'s tests | about 160 s | 11 s |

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

Where the 12.3 million that remain go:

| Share | Where |
|---|---|
| 44% | building the observation: about 250 small vectors per decision (inventory, relationships and their memories, 128 beliefs, routes, vendors, commitments) |
| 8% | scoring methods |
| 12% | matching and expanding storylet offers |
| 4% | binding methods, routes |
| 3% | the battle engine (about 210 allocations a fight) |

## Runtime ideas

**1. A borrowed view.** The biggest thing left. Deciding still builds an owned copy of
everything a player can see, then throws it away. Most of it is the player's own
state (beliefs, relationships, inventory, commitments), which could be read in place.
Give decision code a view that borrows from the world and computes only what is truly
derived (who is here, what vendors quote); make the owned `Observation` from it only
when a view leaves the process or is kept. Rule 2 (agents cannot see the world) holds
as long as the borrowed view exposes exactly what the owned one does, and a test can
check that by building both. Cost: `agent.rs` is five thousand lines written against
the owned types. Worth doing before the enrichment campaign adds conditions, a sheet,
stocks and a home to every view.

**2. Finish the id change.** `NamedPlayer { id }` and its dozen siblings are now
wrappers around one field. Replace them with the ids. No speed in it; it removes a
lie from every type name and about four hundred `.id`s. Mechanical.

**3. Names resolved once, not compared at run time.** Code still asks for things by
string: `record("career-change")`, `fact_kind(content, "vendor-price")`, curves and
considerations found by name, `def.complete == "knowledge-sales-at-least"`, a memory's
kind tested with `contains("broken")`. Resolve every name the code refers to into an
id when the pack loads (a table of well-known ids in `Content`, filled and checked by
the registry that already lists these names). A typo becomes a load error instead of a
branch that never fires, and a string comparison becomes an integer one.

**4. Storylet matching does not scale.** About a tenth of a run at a hundred players
and the reason a thousand-player bench did not finish in eleven minutes. Candidates
are found by scanning; index them by where people are and what role they could fill.
Needed before any larger world; not urgent at a hundred.

**5. One belief per living player.** Every belief set sits at its cap of 128, and a
visit to the Monument of Life churns it with a hundred "is alive" facts. `learn` is
still about 8% of a run because of it. A set of ids believed dead would hold the same
knowledge in thirteen bytes. This changes what is believed and forgotten, so it is a
behaviour change to be judged by batch, not an optimization.

**6. Small things with fixed sizes.** A mind has at most three goals; an intention a
handful of steps and three reasons; a goal's abandonment record two or three entries.
Each is a heap vector today. A fixed-capacity vector type in `a2-base` (no dependency)
would take them off the heap. Do after the borrowed view, which removes most copies of
them anyway.

**7. Validating a turn builds a view again.** An act taken through a storylet offer is
checked by observing the player a second time and recomputing the offers. Pass the
offer that was taken, or check it against the world directly.

**8. Three tries a decision.** A rejected turn is decided again, up to three times, each
with a fresh view. Rejections are rare; when they are not, something is wrong with the
method that proposed the turn. Count them in the batch metrics before spending effort.

**9. The world owns copies of both packs.** Which is why probing a fight for an
external controller clones 12.6 MB. Hold them by shared reference. Only matters once
someone plays a fight by hand.

**10. The battle engine.** About 7% of a run's time and 3% of its allocations, with a
flat profile. Leave it alone until something above it stops hiding it. If it ever
matters: the state digest is a full serialization per fight, and the legal-intent list
is rebuilt per decision.

**Not recommended:**

- *A faster allocator.* It would hide the count without lowering it, and add a
  dependency. Lower the count first; then there is little for it to speed up.
- *Caching views between decisions.* What may change between two decisions of one
  player is nearly everything. An invalidation bug here is a determinism bug.
- *Threads inside a run.* Runs are already parallel across seeds. Within a run, order
  is the contract.

## Bloat ideas

What `worldlab` still links: `serde` and `serde_json`, `postcard`, `blake3`, `rayon`,
`lexopt`, and through the compiler `schemars`. Fifty-five packages, of which the
project's own are eleven.

**1. Card tooling out of the compiler's library.** `schemars` (twenty packages) is in
every tool's build only because the content-card checker lives in `a2-cardinal`'s
library, and it is the larger half of that crate's build time (8.1 s with it, 4.4 s
without). Move `cards.rs`, `import.rs` and `import_floors.rs` into a crate of their
own (`a2-cards`, a binary) that depends on the compiler. Nothing at run time reads a
card.

**2. `rayon` for two loops.** It is used to run seeds side by side and for the
battlelab suites. `std::thread::scope` over a shared counter does the same in about
thirty lines and drops six packages (the crossbeam family). Measure first that the
suites do not get slower: rayon's work stealing matters when tasks are uneven, and
fights are.

**3. `serde`, on hold.** The numbers that would decide it: 302 derives, of which 136
are in `a2-battle`; `postcard` for packs, saves and the state digests determinism
rests on; `serde_json` for run metadata, metrics and the text client. The vendored
`miniserde` handles named structs and unit enums only, and JSON only. Three ways out,
cheapest first:
   - *Keep serde, drop `serde_json` from the hot tools*: metrics and metadata are
     simple enough to write by hand; saves little.
   - *Own the binary format*: a small `Encode`/`Decode` pair of traits with a derive we
     write (it only has to handle the shapes this workspace has), used for packs, saves
     and digests; JSON stays at the two or three places a person reads it. This removes
     `postcard` and most of what `serde_derive` expands to, and makes the digest a
     thing we define instead of a property of someone's wire format.
   - *Extend the vendored miniserde* to tuple structs, data enums and the attributes in
     use, plus a binary codec over its data model. The largest change, for the same end.
   The second is the one I would do, after the borrowed view, and only if build time
   is still the complaint: a clean `a2-battle` is ten seconds, most of it derives.

**4. Tests that rebuild the world.** `a2-battlelab`'s tests take about a minute and
`a2-worldlab`'s about half that, mostly compiling packs and running whole worlds again
in each test. Share one compiled pack and one finished run per test binary (a
`OnceLock`, as the card tests already do). The compiler's own suite went from 160 s to
11 s for a related reason.

**5. `worldlab`'s tests depend on `a2-battlelab`** for three constants. Move the
bounds they share into `a2-battle-text`, where the thing they bound lives.

**6. The report is 4.9 MB** for one world, and half of it is codex entries: every
technique of sixteen weapon types, on a floor where everyone carries a sword. Emit an
entry only if something on the page links to it.

**7. Stale things on disk.** `experiments/acceptance.py` expects run format 1;
`docs/battle/baseline-*.json` and `docs/battle/evidence/` are measurements of a resolver
that no longer exists; `web/` and its `node_modules` are untracked leftovers of the
deleted toolchain; `batches/` and `runs/` grow by gigabytes a batch. Delete the first
three; give the last two a `make clean-runs`.

**8. One very large file.** `crates/sim/src/agent.rs` is 5,057 lines, about half of it
tests. It compiles as one unit and every edit to a consideration rebuilds all of it.
Split by what it decides (careers and goals; methods and binding; proposals and
replies; travel and routes; the tests beside each). No behaviour in it; a real
improvement to edit-compile-test time in the file touched most.

## How this was measured

A sampling allocator in a scratch checkout: it counts every allocation and records the
call stack of one in 499, built with inlining off so the stacks are readable. It is
not in the repository; `git log` for this file's first commit says where the numbers
came from. Behaviour was held fixed throughout: world hashes where the saved shape did
not change, and every metric of a twenty-seed batch where it did.
