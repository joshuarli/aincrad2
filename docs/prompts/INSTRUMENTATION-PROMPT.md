# Prompt: know why a world came out as it did

You are working in aincrad2, a deterministic Rust simulation of a death game: two hundred
people climbing a castle of floors, with fights, trades, homes, medicine, knowledge and a
dozen other subsystems acting on each other. Read `AGENTS.md` first and obey it
(determinism, no floats in the deterministic crates, no HashMap, numbers in content not
Rust, no formatters, never push, comments never cite documents or milestones, code is dense
and unformatted with very long lines: match it, never reformat). Read `docs/worldlab.md`
(the CLI: `run`, `world`, `batch`, `compare`, `why`, `trace`, `summary`; §6 batches and §8
evaluation) and `docs/TUNING.md`.

## The problem

There are so many mechanics that nobody can tell which subsystem decided an outcome. A
world may fail to clear its second floor and the tools say only where the pipeline stopped
("36 raids called, none mustered"), not why. The numbers that might fix it are not obvious,
and whether a change helped cannot be told from three seeds, because the final outcome (the
day a floor falls) varies by a factor of two between seeds. What exists is a few hundred
end-of-run counters per world (`crates/analysis/src/metrics.rs`), a paired comparison of two
batches (`worldlab compare`), `why` and `trace` for one decision, and content overlays
(`experiments/`).

The owner's central question, which is your acceptance test: **when a seed cannot complete
a floor, is it easy to determine why, are the knobs to adjust obvious, and is the effect of
adjusting one easy to discern?** Today the answer to all three is no.

## The constraint

Not everything can be recorded: a run is hundreds of thousands of decisions, and state and
disk have gates (`docs/architecture.md` §11; state must not grow with run length; the
chronicle has a budget of bytes per player-day). Everything you add is an **aggregate**:
counters keyed by small fixed enums, and rows per week. Kilobytes per run. No per-event
logs, no per-decision records beyond the sampled traces that exist. Say what each addition
costs in state and on disk.

## Build

1. **Reasons at every gate.** Wherever the simulation or a decision says no, it already
   knows why; count it. One tally keyed by (stage, reason), both small enums named for the
   domain, bumped at the place the refusal happens. Cover first the pipelines whose ends are
   the outcomes people care about, each as an ordered funnel from intent to result:
   - **a boss falls**: someone wants it → a raid is called → people sign up → they qualify
     (level, place, alive, free) → they arrive → the raid musters → it reaches the room → it
     wins. Every drop-out by reason (too few signed, under the level asked, on another
     floor, did not know the way, the way was shut, busy with another promise, hurt, not
     there in time, the caller left, fled, wiped out).
   - **a thing is made**: someone holds the trade → knows a recipe → has the fuel and the
     keys → reaches and can pay a station → makes it → someone takes it (sold, used, kept).
   - **someone goes up a floor**, **takes a home**, **is treated in time**, **keeps a
     promise**, and the others you find while reading the decision code: wherever a
     contributor's candidates are filtered or a resolver returns a `Failure`.
   The rejected-action failures the protocol already returns are a start; decisions that
   never became an action (a candidate not offered) are the larger part and are not counted
   anywhere today.
2. **`worldlab stuck RUN [--at DAY]`.** For the frontier goal (the lowest boss not fallen)
   walk its funnel's preconditions in order against the saved world and print the first
   that fails, with the numbers: how many are alive, how many on that floor, how many meet
   the boss's ask, how many of those have the goal, how many signed the last call and what
   became of each. Then the same for each stage after it, so the reader sees how far short
   each is. It reads the saved run and the tallies; it does not re-simulate.
3. **A ledger of flows.** Col by source and by sink (monsters, quests, sales to shops by
   kind of thing; food, beds, rent, gear, remedies, fees, care, lost with the dead), and
   every item kind by how it came into the world and how it left (dropped, made, bought,
   found; eaten, used, broken, sold, lost), each by week. It must balance: what entered
   less what left is what is held, checked by a test and by `validate_invariants`. The
   history page's economy block reads it, with no remainder.
4. **A weekly series** of the state of the world: for each floor, the living there and
   their level at the tenth, middle and ninetieth; purses the same; housed; fed; hurt and
   infected; each trade's practitioners and output; each town's prices; beliefs held. About
   fifty numbers a week, written with the run. A stall is the week a line goes flat.
5. **Ablation and sweeps.** `worldlab ablate [--seeds …]` runs the batch once whole and
   once with each subsystem switched off in turn (a pack can already be built without its
   eating, leisure, medicine, shelf, styles or cast rules: tests do it; make each a named
   switch) and prints, per subsystem, what moved and by how much with the paired interval
   `compare` computes. `worldlab sweep NAME=A..B[:STEP]` does the same along one content
   number. Both report the **funnel rates of item 1 first** and the final outcomes second:
   a rate such as "share of called raids that muster" varies far less between seeds than
   the day a floor falls, which is what lets three seeds show an effect. Say, from
   measurement, how many seeds each kind of figure needs to show a tenth's change.
6. **Which numbers matter.** From a sweep of every tuning number that is read on the path
   to a boss falling (generate the list from the code that reads them; do not hand-pick),
   write the table `docs/TUNING.md` lacks: each number, what reads it, and which funnel
   rate moves when it does, strongest first. A number nothing reads, or that moves nothing,
   is listed as such.

## Prove it on the live question

A three-floor world of two hundred people (`content/pack.kdl` builds floors 1 to 3) has at
times cleared floor 1 near day 41 and then stalled on floor 2: dozens of raids called on
the field boss and none mustering, a third of those who go up dying there. Whatever the
state of that is when you start, use your tools on three seeds and write, in your report:
what `stuck` prints; the funnel with its reasons; which subsystem's ablation changes it;
which numbers the sweep says matter; and one change, made in content, with the before and
after funnel rates. If the cause is a bug and not a number, say so and fix it with a
failing test first. Do not tune numbers to force a clear.

## Rules of work

- Tests: every tally is bumped where its refusal happens (a test per funnel that drives one
  person through and one into each refusal); the ledger balances on a real world; `stuck`
  names the right stage on a world built to fail at each; `ablate` with nothing switched
  off reproduces the batch exactly.
- Performance: measure time per decision and state per player before and after on one
  seed; the tallies must cost under one per cent of either.
- No clippy, no release builds, no formatters. At the end `make check` and
  `cargo test --workspace`; regenerate and commit locks if content changes. Commit each of
  the six as its own commit (message in a file, `git commit -F`). Never push. Document the
  new commands in `docs/worldlab.md` and the table in `docs/TUNING.md`.

## Report back

For each of the six what it gives, quoted from real output; what it costs; the write-up of
the live question above; and a plain answer to the owner's central question as it stands
after your work.
